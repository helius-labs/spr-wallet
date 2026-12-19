import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart'
    show ExternalLibrary;
import 'package:flutter_test/flutter_test.dart';
import 'package:spr_mobile/spr_mobile.dart';

// Deterministic RFC 8032 Ed25519 test accounts (seeds [1; 32] and [2; 32])
// and ownerA's signature over `derivationMessage(ownerA)`.
const _ownerA = 'AKnL4NNf3DGWZJS6cPknBuEGnVsV4A4m5tgebLHaRSZ9';
final _ownerADerivationSignature = Uint8List.fromList(const [
  212, 107, 170, 196, 2, 149, 207, 252, 104, 204, 11, 171, 171, 181, 185, 102,
  157, 48, 54, 237, 231, 33, 240, 243, 29, 20, 168, 107, 78, 12, 31, 183,
  244, 142, 85, 157, 180, 241, 62, 20, 193, 153, 114, 193, 156, 203, 130, 16,
  80, 6, 140, 28, 18, 65, 87, 147, 215, 233, 218, 253, 0, 194, 145, 0,
]);
const _ownerB = '9hSR6S7WPtxmTojgo6GG3k4yDPecgJY292j7xrsUGWBu';

const _config = WalletConfig(
  rpcUrl: 'https://rpc.example',
  indexerUrl: 'https://indexer.example/v1/spr',
  proverUrl: 'http://127.0.0.1:3001',
);

String? _resolveNativeLibraryPath() {
  final configured = Platform.environment['SPR_MOBILE_LIB_PATH'];
  if (configured != null && configured.isNotEmpty) {
    if (!File(configured).existsSync()) {
      throw StateError('SPR_MOBILE_LIB_PATH does not exist: $configured');
    }
    return configured;
  }
  final fileName = Platform.isMacOS
      ? 'libspr_mobile.dylib'
      : Platform.isLinux
      ? 'libspr_mobile.so'
      : Platform.isWindows
      ? 'spr_mobile.dll'
      : null;
  if (fileName == null) return null;
  for (final profile in const ['debug', 'release']) {
    final candidate = File('../../target/$profile/$fileName');
    if (candidate.existsSync()) {
      return candidate.absolute.path;
    }
  }
  return null;
}

class _FixedDerivationSigner implements SolanaSigner {
  _FixedDerivationSigner({this.txSignature});

  final Uint8List? txSignature;
  PreparedTransaction? lastTransaction;

  @override
  String get publicKey => _ownerA;

  @override
  Future<Uint8List> signMessage(
    Uint8List message, {
    PreparedTransaction? transaction,
  }) async {
    if (transaction == null) return _ownerADerivationSignature;
    lastTransaction = transaction;
    return txSignature ?? Uint8List(64);
  }
}

TransportResponse _cannedTransport(
  TransportRequest request, {
  int? outputTreeId = 2,
  int blockHeight = 1,
}) {
  final query = jsonDecode(utf8.decode(request.body)) as Map<String, dynamic>;
  final method = query['method'] as String? ?? '';
  final id = query['id'] ?? 0;
  final Object result;
  if (request.url.startsWith('https://indexer.example/')) {
    result = {
      'context': {'blockTime': 0, 'slot': 42},
      'outputTreeId': ?outputTreeId,
      'data': const <Object>[],
      'paginationToken': null,
    };
  } else if (method == 'getSlot') {
    result = 42;
  } else if (method == 'getBlockHeight') {
    result = blockHeight;
  } else if (method == 'getLatestBlockhash') {
    result = {
      'context': {'slot': 42},
      'value': {
        'blockhash': '11111111111111111111111111111111',
        'lastValidBlockHeight': 100,
      },
    };
  } else if (method == 'getSignaturesForAddress') {
    // What `abandon` looks through for an expired handed-out transaction:
    // the signer has no transactions, so it never landed.
    result = const <Object>[];
  } else {
    result = {'context': {'slot': 42}, 'value': null};
  }
  final reply = {'jsonrpc': '2.0', 'id': id, 'result': result};
  return TransportResponse(
    status: 200,
    headers: const {'content-type': 'application/json'},
    body: Uint8List.fromList(utf8.encode(jsonEncode(reply))),
  );
}

void main() {
  final libPath = _resolveNativeLibraryPath();
  final skipReason = libPath == null
      ? 'native library not built; run `cargo build -p spr_mobile` or set SPR_MOBILE_LIB_PATH'
      : null;

  setUpAll(() async {
    if (libPath == null) return;
    await RustLib.init(externalLibrary: ExternalLibrary.open(libPath));
  });

  test('native bridge enforces u64 boundaries without truncation', () async {
    expect(sdkVersion(), isNotEmpty);

    final wallet = await SprWallet.open(
      config: _config,
      signer: _FixedDerivationSigner(),
      transport: (r) async => _cannedTransport(r),
    );
    addTearDown(wallet.close);

    final maxU64 = (BigInt.one << 64) - BigInt.one;
    final overU64 = (BigInt.one << 64) + BigInt.from(7);

    // Out-of-range values fail before crossing FRB instead of truncating.
    await expectLater(wallet.prepareDeposit(overU64), throwsArgumentError);
    await expectLater(
      wallet.prepareDeposit(BigInt.one, priorityFeeLamports: -BigInt.one),
      throwsArgumentError,
    );

    // Exact u64::MAX crosses the real FRB bridge with zero truncation.
    final atMax = await wallet.prepareDeposit(
      maxU64,
      priorityFeeLamports: BigInt.from(5000),
    );
    expect((atMax.operation as Operation_Deposit).amount, maxU64);
    expect(atMax.priorityFeeLamports, BigInt.from(5000));
    await wallet.cancel(atMax);
  }, skip: skipReason);

  test('native bridge binds exported keys to their owner', () async {
    final wallet = await SprWallet.open(
      config: _config,
      signer: _FixedDerivationSigner(),
      transport: (r) async => _cannedTransport(r),
    );
    addTearDown(wallet.close);

    final exported = await wallet.exportKeys();
    expect(exported.owner, _ownerA);

    final reopened = await SprWallet.openWithKeys(
      config: _config,
      solanaPublicKey: _ownerA,
      keys: exported,
      transport: (r) async => _cannedTransport(r),
    );
    addTearDown(reopened.close);
    expect(reopened.shieldedAddress, wallet.shieldedAddress);

    await expectLater(
      SprWallet.openWithKeys(
        config: _config,
        solanaPublicKey: _ownerB,
        keys: exported,
        transport: (r) async => _cannedTransport(r),
      ),
      throwsA(isA<WalletError_InvalidWalletKeys>()),
    );
  }, skip: skipReason);

  test('native bridge auto-cancels convenience deposit on invalid signature', () async {
    final signer = _FixedDerivationSigner(txSignature: Uint8List(64));
    final wallet = await SprWallet.open(
      config: _config,
      signer: signer,
      transport: (r) async => _cannedTransport(r),
    );
    addTearDown(wallet.close);

    // Invalid signature from signer triggers automatic cancel in _signAndSubmit.
    await expectLater(
      wallet.deposit(BigInt.from(1000)),
      throwsA(isA<WalletError_SignatureInvalid>()),
    );
    final pending = signer.lastTransaction;
    expect(pending, isNotNull);
    await expectLater(
      wallet.cancel(pending!),
      throwsA(isA<WalletError_UnknownPendingTransaction>()),
    );
  }, skip: skipReason);

  test('native bridge exports, restores across restart, and abandons expired external tx', () async {
    var blockHeight = 100;
    Future<TransportResponse> transport(TransportRequest r) async =>
        _cannedTransport(r, blockHeight: blockHeight);

    final wallet = await SprWallet.open(
      config: _config,
      signer: _FixedDerivationSigner(),
      transport: transport,
    );
    final keys = await wallet.exportKeys();

    // Prepare a sponsored registration and export partially signed (External).
    final sponsored = await wallet.prepareRegistration(feePayer: _ownerB);
    expect(sponsored, isNotNull);
    await wallet.signedTransaction(sponsored!, const []);

    final listed = await wallet.pendingTransactions();
    expect(listed, hasLength(1));
    expect(listed.single.id, sponsored.pendingId);
    expect(listed.single.status, const PendingStatus.external_());

    final journal = await wallet.exportPending();
    expect(journal, isNotEmpty);
    await wallet.close();

    // Reopen fresh wallet (simulating restart) and restore journal.
    final reopened = await SprWallet.openWithKeys(
      config: _config,
      solanaPublicKey: _ownerA,
      keys: keys,
      transport: transport,
    );
    addTearDown(reopened.close);

    final restoredIds = await reopened.restorePending(journal);
    expect(restoredIds, hasLength(1));
    expect((await reopened.pendingTransactions()).single.id, restoredIds.single);

    // Corrupted journal bytes fail with InvalidPendingJournal.
    await expectLater(
      reopened.restorePending(Uint8List.fromList(const [1, 2, 3])),
      throwsA(isA<WalletError_InvalidPendingJournal>()),
    );

    // Abandon refused while blockHeight <= lastValidBlockHeight (100).
    await expectLater(
      reopened.abandon(restoredIds.single),
      throwsA(isA<WalletError_PendingNotExpired>()),
    );

    // Once blockHeight passes expiry, abandon releases the entry.
    blockHeight = 101;
    final outcome = await reopened.abandon(restoredIds.single);
    expect(outcome, isNull);
    expect(await reopened.pendingTransactions(), isEmpty);
  }, skip: skipReason);
}
