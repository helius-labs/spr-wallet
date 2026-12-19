import 'dart:async';
import 'dart:typed_data';

import 'package:flutter_rust_bridge/flutter_rust_bridge.dart' as frb;
import 'package:flutter_test/flutter_test.dart';
import 'package:http/http.dart' as http;
import 'package:http/testing.dart';
import 'package:spr_mobile/spr_mobile.dart';
import 'package:spr_mobile/testing.dart';

const owner = 'Owner1111111111111111111111111111111111111';
const config = WalletConfig(
  rpcUrl: 'https://rpc.example',
  indexerUrl: 'https://indexer.example',
  proverUrl: 'https://prover.example',
);

final savedKeys = WalletKeys(
  owner: owner,
  viewingPrivateKey: Uint8List.fromList([1]),
  viewingPublicKey: Uint8List.fromList([2]),
  nullifierPrivateKey: Uint8List.fromList([3]),
  nullifierPublicKey: Uint8List.fromList([4]),
  retiredViewingPrivateKeys: [Uint8List.fromList([5])],
);

TransportResponse responseOf(TransportOutcome outcome) =>
    (outcome as TransportOutcome_Response).field0;

TransportFailure failureOf(TransportOutcome outcome) =>
    (outcome as TransportOutcome_Failure).field0;

class RecordingSigner implements SolanaSigner {
  final requests = <(Uint8List, PreparedTransaction?)>[];
  Future<void> Function()? whenAsked;

  @override
  String get publicKey => owner;

  @override
  Future<Uint8List> signMessage(
    Uint8List message, {
    PreparedTransaction? transaction,
  }) async {
    requests.add((message, transaction));
    await whenAsked?.call();
    return Uint8List.fromList([...message.reversed]);
  }
}

class DecliningSigner extends RecordingSigner {
  @override
  Future<Uint8List> signMessage(
    Uint8List message, {
    PreparedTransaction? transaction,
  }) async {
    if (requests.isNotEmpty) throw StateError('declined');
    return super.signMessage(message, transaction: transaction);
  }
}

class FakePending implements PreparedTransaction {
  FakePending(
    this.message, {
    this.signers = const [owner],
    this.height = 100,
    this.operation = const Operation.registration(enableMerging: false),
    BigInt? priorityFeeLamports,
  }) : priorityFeeLamports = priorityFeeLamports ?? BigInt.zero;

  @override
  final Uint8List message;
  @override
  final List<String> signers;
  final int height;
  @override
  final Operation operation;
  @override
  final BigInt priorityFeeLamports;

  @override
  String get pendingId => '1:1';

  @override
  BigInt get lastValidBlockHeight => BigInt.from(height);

  @override
  String get feePayer => signers.first;

  @override
  void dispose() {}

  @override
  bool get isDisposed => false;
}

class FakeWallet implements Wallet {
  final submitted = <(PreparedTransaction, List<Uint8List>)>[];
  final cancelled = <PreparedTransaction>[];
  final signedTxCalls = <(PreparedTransaction, List<TransactionSignature>)>[];
  final reconciled = <PreparedTransaction>[];
  final reconciledExternal = <(PreparedTransaction, String)>[];
  final reconciledSignatures = <(String, BigInt?, bool)>[];
  final priorityFees = <BigInt?>[];
  final events = <String>[];

  Completer<void>? holdScan;
  WalletError? scanError;
  WalletError? submitError;
  Object? shieldedAddressError;
  bool disposed = false;
  List<String> spendSigners = const [owner];
  RegistrationStatus status = const RegistrationStatus.registered(
    mergingEnabled: true,
  );
  TransactionOutcome nextOutcome = TransactionOutcome.indexed(
    signature: 'sig1',
    slot: BigInt.from(42),
  );

  @override
  String shieldedAddress() {
    if (shieldedAddressError case final error?) throw error;
    return 'shielded';
  }

  @override
  Future<WalletKeys> exportKeys() async => savedKeys;

  @override
  Future<RegistrationStatus> registrationStatus() async => status;

  @override
  Future<ScanResult> scan() async {
    events.add('scan start');
    await holdScan?.future;
    events.add('scan end');
    if (scanError case final error?) throw error;
    return ScanResult(
      balances: const [],
      activity: const [],
      spendableUtxos: const [],
      unresolvedAssetIds: frb.Uint64List(0),
      unresolvedMints: const [],
    );
  }

  @override
  Future<PreparedTransaction?> prepareRegistration({
    required bool enableMerging,
    String? feePayer,
    BigInt? priorityFeeLamports,
  }) async {
    priorityFees.add(priorityFeeLamports);
    return switch (status) {
      RegistrationStatus_Registered() => null,
      RegistrationStatus_Conflict() => throw const WalletError.registrationConflict(
        owner: owner,
      ),
      RegistrationStatus_NotRegistered() => FakePending(
        Uint8List.fromList([3]),
        operation: Operation.registration(enableMerging: enableMerging),
      ),
    };
  }

  @override
  Future<PreparedTransaction?> prepareMerging({
    required bool enabled,
    BigInt? priorityFeeLamports,
  }) async {
    priorityFees.add(priorityFeeLamports);
    final current = switch (status) {
      RegistrationStatus_Registered(:final mergingEnabled) => mergingEnabled,
      _ => false,
    };
    return enabled == current
        ? null
        : FakePending(
            Uint8List.fromList([5]),
            operation: Operation.merging(enabled: enabled),
          );
  }

  @override
  Future<PreparedTransaction> prepareDeposit({
    String? mint,
    required BigInt amount,
    BigInt? priorityFeeLamports,
  }) async {
    priorityFees.add(priorityFeeLamports);
    return FakePending(
      Uint8List.fromList([1, 2]),
      operation: Operation.deposit(
        mint: mint,
        amount: amount,
        createsSplInterface: false,
      ),
      priorityFeeLamports: priorityFeeLamports,
    );
  }

  @override
  Future<PreparedTransaction> prepareSpend({
    required List<Payment> payments,
    String? mint,
    String? feePayer,
    BigInt? priorityFeeLamports,
  }) async {
    priorityFees.add(priorityFeeLamports);
    return FakePending(
      Uint8List.fromList([7, 8]),
      signers: spendSigners,
      operation: Operation.spend(
        mint: mint,
        payments: payments,
        createdTokenAccounts: const [],
      ),
    );
  }

  @override
  Future<PreparedTransaction> prepareMerge({
    String? mint,
    int? maxInputs,
    String? feePayer,
    BigInt? priorityFeeLamports,
  }) async {
    priorityFees.add(priorityFeeLamports);
    return FakePending(
      Uint8List.fromList([6]),
      operation: Operation.merge(mint: mint, amount: BigInt.two),
    );
  }

  @override
  Future<TransactionOutcome> submit({
    required PreparedTransaction pending,
    required List<Uint8List> signatures,
  }) async {
    submitted.add((pending, signatures));
    if (submitError case final error?) throw error;
    return nextOutcome;
  }

  @override
  Future<Uint8List> signedTransaction({
    required PreparedTransaction pending,
    required List<TransactionSignature> signatures,
  }) async {
    signedTxCalls.add((pending, signatures));
    return Uint8List.fromList([9, 9, 9]);
  }

  @override
  Future<TransactionOutcome> reconcile({
    required PreparedTransaction pending,
  }) async {
    reconciled.add(pending);
    return nextOutcome;
  }

  @override
  Future<TransactionOutcome> reconcileExternal({
    required PreparedTransaction pending,
    required String signature,
  }) async {
    reconciledExternal.add((pending, signature));
    return nextOutcome;
  }

  @override
  Future<TransactionOutcome> reconcileSignature({
    required String signature,
    BigInt? lastValidBlockHeight,
    required bool needsIndexing,
  }) async {
    reconciledSignatures.add((signature, lastValidBlockHeight, needsIndexing));
    return nextOutcome;
  }

  @override
  Future<void> cancel({required PreparedTransaction pending}) async {
    cancelled.add(pending);
  }

  @override
  Future<List<PendingTransaction>> pendingTransactions() async => const [];

  @override
  Future<Uint8List> exportPending() async => Uint8List(0);

  @override
  Future<List<String>> restorePending({required List<int> journal}) async =>
      const [];

  @override
  Future<TransactionOutcome> reconcilePendingId({
    required String pendingId,
  }) async => nextOutcome;

  @override
  Future<TransactionOutcome> reconcileExternalId({
    required String pendingId,
    required String signature,
  }) async => nextOutcome;

  @override
  Future<TransactionOutcome?> abandon({required String pendingId}) async =>
      null;

  @override
  void dispose() {
    events.add('dispose');
    disposed = true;
  }

  @override
  bool get isDisposed => disposed;
}

class FakeBackend implements WalletBackend {
  FakeBackend(this.wallet);

  final FakeWallet wallet;
  WalletConfig? config;
  Uint8List? openedWith;
  WalletKeys? openedWithKeys;
  NativeTransport? transport;

  @override
  Future<Uint8List> derivationMessage(String solanaPubkey) async =>
      Uint8List.fromList(solanaPubkey.codeUnits);

  @override
  Future<Wallet> open(
    WalletConfig config,
    String solanaPubkey,
    Uint8List derivationSignature,
    NativeTransport transport,
  ) async {
    this.config = config;
    openedWith = derivationSignature;
    this.transport = transport;
    return wallet;
  }

  @override
  Future<Wallet> openWithKeys(
    WalletConfig config,
    String solanaPubkey,
    WalletKeys keys,
    NativeTransport transport,
  ) async {
    this.config = config;
    openedWithKeys = keys;
    this.transport = transport;
    return wallet;
  }
}

class _Unprintable {
  @override
  String toString() => throw StateError('cannot format');
}

Future<(SprWallet, FakeWallet, RecordingSigner, FakeBackend)> openWallet({
  RecordingSigner? signer,
}) async {
  final native = FakeWallet();
  final backend = FakeBackend(native);
  final effectiveSigner = signer ?? RecordingSigner();
  final wallet = await SprWallet.open(
    config: config,
    signer: effectiveSigner,
    backend: backend,
  );
  return (wallet, native, effectiveSigner, backend);
}

void main() {
  test('opens from derivation signature and exports keys with retired keys', () async {
    final (wallet, _, signer, backend) = await openWallet();
    expect(wallet.shieldedAddress, 'shielded');
    expect(signer.requests.single.$1, Uint8List.fromList(owner.codeUnits));
    expect(signer.requests.single.$2, isNull);
    expect(
      backend.openedWith,
      Uint8List.fromList(owner.codeUnits.reversed.toList()),
    );
    final keys = await wallet.exportKeys();
    expect(keys.retiredViewingPrivateKeys, hasLength(1));
  });

  test('openWithKeys rejects mismatched signer and opens without signer', () async {
    await expectLater(
      SprWallet.openWithKeys(
        config: config,
        solanaPublicKey: 'Other1111111111111111111111111111111111111',
        keys: savedKeys,
        signer: RecordingSigner(),
        backend: FakeBackend(FakeWallet()),
      ),
      throwsArgumentError,
    );

    final native = FakeWallet();
    final wallet = await SprWallet.openWithKeys(
      config: config,
      solanaPublicKey: owner,
      keys: savedKeys,
      backend: FakeBackend(native),
    );
    await expectLater(wallet.deposit(BigInt.from(10)), throwsStateError);
    final prepared = await wallet.prepareDeposit(BigInt.from(10));
    expect(prepared.feePayer, owner);
  });

  test('refuses plaintext URLs off loopback with default transport', () async {
    const plaintext = 'http://10.0.2.2:8899/?api-key=secret';
    const redacted = 'http://10.0.2.2:8899/?api-key=redacted';

    await expectLater(
      SprWallet.open(
        config: const WalletConfig(
          rpcUrl: plaintext,
          indexerUrl: 'https://indexer.example',
          proverUrl: 'https://prover.example',
        ),
        signer: RecordingSigner(),
        backend: FakeBackend(FakeWallet()),
      ),
      throwsA(
        isA<ArgumentError>()
            .having((e) => e.name, 'name', 'rpcUrl')
            .having((e) => e.invalidValue, 'invalidValue', redacted),
      ),
    );

    await SprWallet.open(
      config: const WalletConfig(
        rpcUrl: 'http://127.0.0.1:8899',
        indexerUrl: 'http://localhost:8784',
        proverUrl: 'http://[::1]:3001',
      ),
      signer: RecordingSigner(),
      backend: FakeBackend(FakeWallet()),
    );
  });

  test('adapts transport responses, failures, and response-lost status', () async {
    final request = TransportRequest(
      method: 'POST',
      url: 'https://rpc.example',
      headers: const {},
      body: Uint8List(0),
      timeoutMs: 29000,
    );

    Future<TransportOutcome> callWith(SprTransport transport) async {
      final backend = FakeBackend(FakeWallet());
      await SprWallet.open(
        config: config,
        signer: RecordingSigner(),
        transport: transport,
        backend: backend,
      );
      return backend.transport!(request);
    }

    final ok = responseOf(
      await callWith(
        (_) async => TransportResponse(
          status: 200,
          headers: const {'x-ok': '1'},
          body: Uint8List.fromList([7]),
        ),
      ),
    );
    expect(ok.status, 200);
    expect(ok.body, [7]);

    final err = failureOf(await callWith((_) async => throw StateError('down')));
    expect(err.message, 'Bad state: down');
    expect(err.status, isNull);

    expect(
      failureOf(await callWith((_) async => throw _Unprintable())).message,
      'transport error',
    );

    final lost = failureOf(
      await callWith((_) async => throw const TransportResponseLost(200, 'eof')),
    );
    expect(lost.status, 200);
    expect(lost.message, 'eof');

    final badStatus = failureOf(
      await callWith(
        (_) async => TransportResponse(
          status: -1,
          headers: const {},
          body: Uint8List(0),
        ),
      ),
    );
    expect(badStatus.message, contains('outside u16 range'));
    expect(badStatus.status, isNull);
  });

  test('failed open disposes native wallet cleanly', () async {
    final native = FakeWallet()..shieldedAddressError = StateError('boom');
    await expectLater(
      SprWallet.open(
        config: config,
        signer: RecordingSigner(),
        backend: FakeBackend(native),
      ),
      throwsStateError,
    );
    expect(native.disposed, isTrue);
  });

  test('sign-and-submit cancels pending reservation if signer declines', () async {
    final (wallet, native, _, _) = await openWallet(signer: DecliningSigner());
    await expectLater(
      wallet.spend(
        payments: [
          Payment.private(recipient: owner, amount: BigInt.from(100)),
        ],
      ),
      throwsStateError,
    );
    expect(native.cancelled, hasLength(1));
    expect(native.submitted, isEmpty);
  });

  test('sign-and-submit cancels on pre-broadcast signature rejection only', () async {
    final (wallet, native, _, _) = await openWallet();
    addTearDown(wallet.close);

    native.submitError = const WalletError.signatureInvalid();
    await expectLater(
      wallet.spend(
        payments: [Payment.private(recipient: owner, amount: BigInt.one)],
      ),
      throwsA(isA<WalletError_SignatureInvalid>()),
    );
    expect(native.cancelled, hasLength(1));

    native.submitError = WalletError.signatureCountMismatch(
      expected: BigInt.one,
      got: BigInt.zero,
    );
    await expectLater(
      wallet.deposit(BigInt.one),
      throwsA(isA<WalletError_SignatureCountMismatch>()),
    );
    expect(native.cancelled, hasLength(2));

    // Non-signature submit errors (e.g. transport / RPC failures) leave pending
    // management to Rust rather than calling cancel on a submitted entry.
    native.submitError = const WalletError.client(reason: 'rpc down');
    await expectLater(
      wallet.deposit(BigInt.one),
      throwsA(isA<WalletError_Client>()),
    );
    expect(native.cancelled, hasLength(2));
  });

  test('rejects out-of-range u64 and u32 values before crossing the bridge', () async {
    final overU64 = (BigInt.one << 64) + BigInt.from(7);
    final maxU64 = (BigInt.one << 64) - BigInt.one;
    const overU32 = 0x100000000;

    // WalletConfig validation on open / openWithKeys.
    for (final badConfig in [
      WalletConfig(
        rpcUrl: config.rpcUrl,
        indexerUrl: config.indexerUrl,
        proverUrl: config.proverUrl,
        priorityFeeLamports: -BigInt.one,
      ),
      WalletConfig(
        rpcUrl: config.rpcUrl,
        indexerUrl: config.indexerUrl,
        proverUrl: config.proverUrl,
        priorityFeeLamports: overU64,
      ),
      const WalletConfig(
        rpcUrl: 'https://rpc.example',
        indexerUrl: 'https://indexer.example',
        proverUrl: 'https://prover.example',
        maxSpendInputs: -1,
      ),
      const WalletConfig(
        rpcUrl: 'https://rpc.example',
        indexerUrl: 'https://indexer.example',
        proverUrl: 'https://prover.example',
        maxSpendInputs: overU32,
      ),
    ]) {
      final backend = FakeBackend(FakeWallet());
      await expectLater(
        SprWallet.open(
          config: badConfig,
          signer: RecordingSigner(),
          backend: backend,
        ),
        throwsArgumentError,
      );
      expect(backend.config, isNull);
      await expectLater(
        SprWallet.openWithKeys(
          config: badConfig,
          solanaPublicKey: owner,
          keys: savedKeys,
          backend: backend,
        ),
        throwsArgumentError,
      );
      expect(backend.config, isNull);
    }

    final (wallet, native, _, _) = await openWallet();
    addTearDown(wallet.close);

    // Deposit amount & priority fee boundaries.
    await expectLater(wallet.prepareDeposit(overU64), throwsArgumentError);
    await expectLater(wallet.prepareDeposit(-BigInt.one), throwsArgumentError);
    await expectLater(
      wallet.prepareDeposit(BigInt.one, priorityFeeLamports: -BigInt.one),
      throwsArgumentError,
    );
    await expectLater(
      wallet.prepareDeposit(BigInt.one, priorityFeeLamports: overU64),
      throwsArgumentError,
    );

    // Spend payment amounts & priority fee boundaries.
    await expectLater(
      wallet.prepareSpend(
        payments: [Payment.private(recipient: owner, amount: overU64)],
      ),
      throwsArgumentError,
    );
    await expectLater(
      wallet.prepareSpend(
        payments: [Payment.public(recipient: owner, amount: -BigInt.one)],
      ),
      throwsArgumentError,
    );
    await expectLater(
      wallet.prepareSpend(
        payments: [Payment.private(recipient: owner, amount: BigInt.one)],
        priorityFeeLamports: -BigInt.one,
      ),
      throwsArgumentError,
    );

    // Registration, merging, merge, and reconcileSignature boundaries.
    await expectLater(
      wallet.prepareRegistration(priorityFeeLamports: overU64),
      throwsArgumentError,
    );
    await expectLater(
      wallet.prepareMerging(true, priorityFeeLamports: -BigInt.one),
      throwsArgumentError,
    );
    await expectLater(wallet.prepareMerge(maxInputs: -1), throwsRangeError);
    await expectLater(wallet.prepareMerge(maxInputs: overU32), throwsRangeError);
    await expectLater(
      wallet.prepareMerge(priorityFeeLamports: overU64),
      throwsArgumentError,
    );
    await expectLater(
      wallet.reconcileSignature('sig', lastValidBlockHeight: -BigInt.one),
      throwsArgumentError,
    );
    await expectLater(
      wallet.reconcileSignature('sig', lastValidBlockHeight: overU64),
      throwsArgumentError,
    );

    expect(native.priorityFees, isEmpty);
    expect(native.reconciledSignatures, isEmpty);

    // Exact u64::MAX is accepted and forwarded unchanged.
    final atMax = await wallet.prepareDeposit(
      maxU64,
      priorityFeeLamports: maxU64,
    );
    expect((atMax.operation as Operation_Deposit).amount, maxU64);
    expect(atMax.priorityFeeLamports, maxU64);
  });

  test('external signing and reconciliation paths forward arguments cleanly', () async {
    final (wallet, native, _, _) = await openWallet();
    final pending = await wallet.prepareDeposit(BigInt.from(500));

    final wire = await wallet.signedTransaction(pending, [
      TransactionSignature(signer: owner, signature: Uint8List(64)),
    ]);
    expect(wire, [9, 9, 9]);
    expect(native.signedTxCalls, hasLength(1));

    await wallet.reconcile(pending);
    expect(native.reconciled, [pending]);

    await wallet.reconcileExternal(pending, 'extSig');
    expect(native.reconciledExternal, [(pending, 'extSig')]);

    await wallet.reconcileSignature(
      'regSig',
      lastValidBlockHeight: BigInt.from(123),
      needsIndexing: false,
    );
    expect(native.reconciledSignatures, [('regSig', BigInt.from(123), false)]);

    await wallet.cancel(pending);
    expect(native.cancelled, [pending]);
  });

  test('close waits for in-flight calls and blocks subsequent calls', () async {
    final (wallet, native, _, _) = await openWallet();
    native.holdScan = Completer<void>();

    final scanFuture = wallet.scan();
    final closeFuture = wallet.close();

    expect(native.disposed, isFalse);
    await expectLater(
      wallet.registrationStatus(),
      throwsA(const WalletError.walletClosed()),
    );

    native.holdScan!.complete();
    await scanFuture;
    await closeFuture;
    expect(native.disposed, isTrue);
    expect(native.events, ['scan start', 'scan end', 'dispose']);
  });

  test('HttpTransport enforces maxResponseBytes and reports body errors as lost', () async {
    final oversized = HttpTransport(
      client: MockClient.streaming((request, _) async {
        return http.StreamedResponse(
          Stream.value(Uint8List.fromList([1, 2, 3, 4, 5])),
          200,
        );
      }),
    );
    await expectLater(
      oversized.send(
        TransportRequest(
          method: 'GET',
          url: 'https://rpc.example',
          headers: const {},
          body: Uint8List(0),
          maxResponseBytes: 3,
          timeoutMs: 5000,
        ),
      ),
      throwsA(isA<Exception>()),
    );

    final brokenBody = HttpTransport(
      client: MockClient.streaming((request, _) async {
        return http.StreamedResponse(
          Stream<List<int>>.error(StateError('reset')),
          200,
        );
      }),
    );
    await expectLater(
      brokenBody.send(
        TransportRequest(
          method: 'POST',
          url: 'https://rpc.example',
          headers: const {},
          body: Uint8List(0),
          timeoutMs: 5000,
        ),
      ),
      throwsA(
        isA<TransportResponseLost>().having((e) => e.status, 'status', 200),
      ),
    );
  });
}
