import 'dart:async';
import 'dart:typed_data';

import 'http_transport.dart';
import 'rust/api/error.dart'
    show
        WalletError,
        WalletError_SignatureCountMismatch,
        WalletError_SignatureInvalid,
        WalletError_WalletClosed;
import 'rust/api/transport.dart' as native;
import 'rust/api/types.dart' as native;
import 'rust/api/wallet.dart' as native;
import 'rust/api/wallet.dart' show PreparedTransaction;

/// Signs as one Solana account (keystore, wallet adapter, or remote custodian).
/// The Solana private signing key never enters this package.
abstract interface class SolanaSigner {
  /// Base58 public key.
  String get publicKey;

  /// Ed25519 signature over [message].
  Future<Uint8List> signMessage(
    Uint8List message, {
    PreparedTransaction? transaction,
  });
}

/// Sends one HTTP request on behalf of the wallet.
typedef SprTransport =
    Future<native.TransportResponse> Function(native.TransportRequest request);

/// Native transport callback: failures are returned as data rather than thrown.
typedef NativeTransport =
    Future<native.TransportOutcome> Function(native.TransportRequest request);

/// Native backend hook for tests (see `package:spr_mobile/testing.dart`).
abstract interface class WalletBackend {
  Future<Uint8List> derivationMessage(String solanaPubkey);
  Future<native.Wallet> open(
    native.WalletConfig config,
    String solanaPubkey,
    Uint8List derivationSignature,
    NativeTransport transport,
  );
  Future<native.Wallet> openWithKeys(
    native.WalletConfig config,
    String solanaPubkey,
    native.WalletKeys keys,
    NativeTransport transport,
  );
}

/// Minimal stateful private wallet for SOL and SPL tokens over `spr-wallet`.
///
/// Use [scan] for a consistent snapshot of balances, spend limits, activity,
/// and spendable UTXOs. Use the `prepare*` methods with [submit] (or
/// [signedTransaction] + [reconcileExternal]) for external signing flows, or the
/// convenience helpers ([register], [setMerging], [deposit], [spend], [merge])
/// when opened with a [SolanaSigner].
class SprWallet {
  SprWallet._(
    this.solanaPublicKey,
    this._signer,
    this._wallet,
    this.shieldedAddress,
    this._defaultTransport,
  );

  final SolanaSigner? _signer;
  final native.Wallet _wallet;
  final HttpTransport? _defaultTransport;
  final _running = <Future<void>>{};
  Future<void>? _closing;

  /// Shielded address published to the user registry.
  final String shieldedAddress;

  /// Base58 public key of the Solana owner account.
  final String solanaPublicKey;

  bool get isClosed => _closing != null;

  /// Open the wallet controlled by [signer] by signing the Zolana derivation
  /// message once.
  static Future<SprWallet> open({
    required native.WalletConfig config,
    required SolanaSigner signer,
    SprTransport? transport,
    bool allowInsecureHttp = false,
    WalletBackend backend = const _NativeBackend(),
  }) async {
    _validateConfig(config);
    if (transport == null) _refusePlaintext(config, allowInsecureHttp);
    final message = await backend.derivationMessage(signer.publicKey);
    final signature = await signer.signMessage(message);
    return _open(
      signer.publicKey,
      signer,
      transport,
      (nativeTransport) =>
          backend.open(config, signer.publicKey, signature, nativeTransport),
    );
  }

  /// Open the wallet of [solanaPublicKey] from previously exported [keys].
  static Future<SprWallet> openWithKeys({
    required native.WalletConfig config,
    required String solanaPublicKey,
    required native.WalletKeys keys,
    SolanaSigner? signer,
    SprTransport? transport,
    bool allowInsecureHttp = false,
    WalletBackend backend = const _NativeBackend(),
  }) async {
    _validateConfig(config);
    if (signer != null && signer.publicKey != solanaPublicKey) {
      throw ArgumentError.value(
        signer.publicKey,
        'signer',
        'does not sign for $solanaPublicKey',
      );
    }
    if (transport == null) _refusePlaintext(config, allowInsecureHttp);
    return _open(
      solanaPublicKey,
      signer,
      transport,
      (nativeTransport) =>
          backend.openWithKeys(config, solanaPublicKey, keys, nativeTransport),
    );
  }

  static Future<SprWallet> _open(
    String solanaPublicKey,
    SolanaSigner? signer,
    SprTransport? transport,
    Future<native.Wallet> Function(NativeTransport transport) open,
  ) async {
    final http = transport == null ? HttpTransport() : null;
    native.Wallet? wallet;
    try {
      wallet = await open(_nativeTransport(transport ?? http!.send));
      return SprWallet._(
        solanaPublicKey,
        signer,
        wallet,
        wallet.shieldedAddress(),
        http,
      );
    } catch (_) {
      wallet?.dispose();
      http?.close();
      rethrow;
    }
  }

  /// Export shielded keys (active viewing key, retired viewing keys, and
  /// nullifier key) for secure device storage.
  Future<native.WalletKeys> exportKeys() => _call(_wallet.exportKeys);

  /// Current on-chain user-registry status for [solanaPublicKey].
  Future<native.RegistrationStatus> registrationStatus() =>
      _call(_wallet.registrationStatus);

  /// Scan the indexer once and return balances, spend limits, activity,
  /// spendable UTXOs, and unresolved asset IDs/mints.
  Future<native.ScanResult> scan() => _call(_wallet.scan);

  /// Prepare an unsigned registration transaction, or `null` if already
  /// registered.
  Future<PreparedTransaction?> prepareRegistration({
    bool enableMerging = false,
    String? feePayer,
    BigInt? priorityFeeLamports,
  }) => _call(() {
    _requireOptionalU64(priorityFeeLamports, 'priorityFeeLamports');
    return _prepare(
      _wallet.prepareRegistration(
        enableMerging: enableMerging,
        feePayer: feePayer,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  });

  /// Prepare an unsigned transaction toggling UTXO merging, or `null` when
  /// already in the requested state.
  Future<PreparedTransaction?> prepareMerging(
    bool enabled, {
    BigInt? priorityFeeLamports,
  }) => _call(() {
    _requireOptionalU64(priorityFeeLamports, 'priorityFeeLamports');
    return _prepare(
      _wallet.prepareMerging(
        enabled: enabled,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  });

  /// Prepare an unsigned deposit transaction moving public funds into the
  /// shielded pool.
  Future<PreparedTransaction> prepareDeposit(
    BigInt amount, {
    String? mint,
    BigInt? priorityFeeLamports,
  }) => _call(() {
    _requireU64(amount, 'amount');
    _requireOptionalU64(priorityFeeLamports, 'priorityFeeLamports');
    return _prepare(
      _wallet.prepareDeposit(
        mint: mint,
        amount: amount,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  });

  /// Prepare an unsigned shielded spend transaction and reserve its inputs.
  Future<PreparedTransaction> prepareSpend({
    required List<native.Payment> payments,
    String? mint,
    String? feePayer,
    BigInt? priorityFeeLamports,
  }) => _call(() {
    for (var i = 0; i < payments.length; i++) {
      _requireU64(payments[i].amount, 'payments[$i].amount');
    }
    _requireOptionalU64(priorityFeeLamports, 'priorityFeeLamports');
    return _prepare(
      _wallet.prepareSpend(
        payments: payments,
        mint: mint,
        feePayer: feePayer,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  });

  /// Prepare an unsigned merge consolidating the smallest plain UTXOs of
  /// [mint] (SOL when `null`) on one tree.
  Future<PreparedTransaction> prepareMerge({
    String? mint,
    int? maxInputs,
    String? feePayer,
    BigInt? priorityFeeLamports,
  }) => _call(() {
    _requireOptionalU32(maxInputs, 'maxInputs');
    _requireOptionalU64(priorityFeeLamports, 'priorityFeeLamports');
    return _prepare(
      _wallet.prepareMerge(
        mint: mint,
        maxInputs: maxInputs,
        feePayer: feePayer,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  });

  /// Attach [signatures] (in [PreparedTransaction.signers] order), send the
  /// transaction, and wait for confirmation and indexing.
  Future<native.TransactionOutcome> submit(
    PreparedTransaction transaction,
    List<Uint8List> signatures,
  ) => _call(() => _wallet.submit(pending: transaction, signatures: signatures));

  /// Assemble and validate wire-encoded signed transaction bytes for external
  /// broadcast without sending through this wallet's RPC client.
  Future<Uint8List> signedTransaction(
    PreparedTransaction transaction,
    List<native.TransactionSignature> signatures,
  ) => _call(
    () => _wallet.signedTransaction(
      pending: transaction,
      signatures: signatures,
    ),
  );

  /// Reconcile a previously submitted pending transaction.
  Future<native.TransactionOutcome> reconcile(
    PreparedTransaction transaction,
  ) => _call(() => _wallet.reconcile(pending: transaction));

  /// Reconcile a prepared transaction that the application broadcast externally
  /// under [signature].
  Future<native.TransactionOutcome> reconcileExternal(
    PreparedTransaction transaction,
    String signature,
  ) => _call(
    () => _wallet.reconcileExternal(
      pending: transaction,
      signature: signature,
    ),
  );

  /// Recover any transaction by [signature] (e.g. after app restart).
  /// Set [needsIndexing] to `false` for non-pool transactions such as
  /// registration or merging configuration updates.
  Future<native.TransactionOutcome> reconcileSignature(
    String signature, {
    BigInt? lastValidBlockHeight,
    bool needsIndexing = true,
  }) => _call(() {
    _requireOptionalU64(lastValidBlockHeight, 'lastValidBlockHeight');
    return _wallet.reconcileSignature(
      signature: signature,
      lastValidBlockHeight: lastValidBlockHeight,
      needsIndexing: needsIndexing,
    );
  });

  /// Cancel an unsubmitted prepared transaction and release its reserved UTXOs.
  Future<void> cancel(PreparedTransaction transaction) =>
      _call(() => _wallet.cancel(pending: transaction));

  /// Enumerate all active pending transactions held by this wallet.
  Future<List<native.PendingTransaction>> pendingTransactions() =>
      _call(_wallet.pendingTransactions);

  /// Export a versioned, owner-bound binary journal of active post-prepare
  /// pending transactions (`External`, `Submitted`, `Confirmed`) for durable
  /// storage across restarts.
  Future<Uint8List> exportPending() => _call(_wallet.exportPending);

  /// Restore previously exported journal bytes into this wallet and return the
  /// newly assigned pending transaction IDs.
  Future<List<String>> restorePending(Uint8List journal) =>
      _call(() => _wallet.restorePending(journal: journal));

  /// Reconcile a previously submitted pending transaction by [pendingId].
  Future<native.TransactionOutcome> reconcilePendingId(String pendingId) =>
      _call(() => _wallet.reconcilePendingId(pendingId: pendingId));

  /// Reconcile an externally broadcast pending transaction by [pendingId].
  Future<native.TransactionOutcome> reconcileExternalId(
    String pendingId,
    String signature,
  ) => _call(
    () => _wallet.reconcileExternalId(
      pendingId: pendingId,
      signature: signature,
    ),
  );

  /// Explicitly recover an expired `External` or `Submitted` transaction by
  /// [pendingId]. Returns `null` when released without landing on chain, or
  /// the [native.TransactionOutcome] when the transaction landed on chain.
  Future<native.TransactionOutcome?> abandon(String pendingId) =>
      _call(() => _wallet.abandon(pendingId: pendingId));

  /// [prepareRegistration], signed and submitted. `null` when already registered.
  Future<native.TransactionOutcome?> register({
    bool enableMerging = false,
    BigInt? priorityFeeLamports,
  }) async {
    _requireSigner();
    final transaction = await prepareRegistration(
      enableMerging: enableMerging,
      priorityFeeLamports: priorityFeeLamports,
    );
    return transaction == null ? null : _signAndSubmit(transaction);
  }

  /// [prepareMerging], signed and submitted. `null` when already in state.
  Future<native.TransactionOutcome?> setMerging(
    bool enabled, {
    BigInt? priorityFeeLamports,
  }) async {
    _requireSigner();
    final transaction = await prepareMerging(
      enabled,
      priorityFeeLamports: priorityFeeLamports,
    );
    return transaction == null ? null : _signAndSubmit(transaction);
  }

  /// [prepareMerge], signed and submitted by this account.
  Future<native.TransactionOutcome> merge({
    String? mint,
    int? maxInputs,
    BigInt? priorityFeeLamports,
  }) async {
    _requireSigner();
    return _signAndSubmit(
      await prepareMerge(
        mint: mint,
        maxInputs: maxInputs,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  }

  /// [prepareDeposit], signed and submitted.
  Future<native.TransactionOutcome> deposit(
    BigInt amount, {
    String? mint,
    BigInt? priorityFeeLamports,
  }) async {
    _requireSigner();
    return _signAndSubmit(
      await prepareDeposit(
        amount,
        mint: mint,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  }

  /// [prepareSpend], signed and submitted by this account.
  Future<native.TransactionOutcome> spend({
    required List<native.Payment> payments,
    String? mint,
    BigInt? priorityFeeLamports,
  }) async {
    _requireSigner();
    return _signAndSubmit(
      await prepareSpend(
        payments: payments,
        mint: mint,
        priorityFeeLamports: priorityFeeLamports,
      ),
    );
  }

  /// Close this wallet: abort default HTTP requests, wait for in-flight native
  /// calls to finish, and drop native key material.
  Future<void> close() => _closing ??= () {
    _defaultTransport?.close();
    return Future.wait(_running).then((_) => _wallet.dispose());
  }();

  Future<T> _prepare<T extends PreparedTransaction?>(
    Future<T> prepared,
  ) async {
    final value = await prepared;
    _ensureOpen();
    return value;
  }

  SolanaSigner _requireSigner() =>
      _signer ?? (throw StateError('the wallet was opened without a signer'));

  Future<native.TransactionOutcome> _signAndSubmit(
    PreparedTransaction transaction,
  ) async {
    final Uint8List signature;
    try {
      final signers = transaction.signers;
      if (signers.length != 1 || signers.single != solanaPublicKey) {
        throw StateError(
          'the transaction needs other signers: ${signers.join(', ')}',
        );
      }
      signature = await _requireSigner().signMessage(
        transaction.message,
        transaction: transaction,
      );
    } catch (_) {
      await _cancelIfOpen(transaction);
      rethrow;
    }
    try {
      return await submit(transaction, [signature]);
    } on WalletError_SignatureInvalid {
      await _cancelIfOpen(transaction);
      rethrow;
    } on WalletError_SignatureCountMismatch {
      await _cancelIfOpen(transaction);
      rethrow;
    }
  }

  Future<void> _cancelIfOpen(PreparedTransaction transaction) async {
    if (isClosed) return;
    try {
      await cancel(transaction);
    } on WalletError_WalletClosed {
      // Wallet closed concurrently; native handle will be disposed.
    }
  }

  void _ensureOpen() {
    if (isClosed) {
      throw const WalletError.walletClosed();
    }
  }

  Future<T> _call<T>(Future<T> Function() operation) {
    final call = () async {
      _ensureOpen();
      try {
        return await operation();
      } catch (_) {
        _ensureOpen();
        rethrow;
      }
    }();
    final done = call.then<void>((_) {}, onError: (_) {});
    _running.add(done);
    done.whenComplete(() => _running.remove(done));
    return call;
  }
}

final _maxU64 = (BigInt.one << 64) - BigInt.one;
const _maxU32 = 0xffffffff;
const _maxU16 = 0xffff;

void _requireU64(BigInt value, String name) {
  if (value.isNegative || value > _maxU64) {
    throw ArgumentError.value(value, name, 'must fit in u64 (0..=$_maxU64)');
  }
}

void _requireOptionalU64(BigInt? value, String name) {
  if (value != null) _requireU64(value, name);
}

void _requireOptionalU32(int? value, String name) {
  if (value != null && (value < 0 || value > _maxU32)) {
    throw RangeError.range(value, 0, _maxU32, name);
  }
}

void _validateConfig(native.WalletConfig config) {
  _requireOptionalU32(config.maxSpendInputs, 'config.maxSpendInputs');
  _requireOptionalU64(
    config.priorityFeeLamports,
    'config.priorityFeeLamports',
  );
}

NativeTransport _nativeTransport(SprTransport send) => (request) async {
  try {
    final response = await send(request);
    if (response.status < 0 || response.status > _maxU16) {
      return native.TransportOutcome.failure(
        native.TransportFailure(
          message: 'HTTP status ${response.status} outside u16 range',
        ),
      );
    }
    return native.TransportOutcome.response(response);
  } on TransportResponseLost catch (lost) {
    final status = lost.status >= 0 && lost.status <= _maxU16
        ? lost.status
        : null;
    return native.TransportOutcome.failure(
      native.TransportFailure(
        message: _message(lost.cause),
        status: status,
      ),
    );
  } catch (error) {
    return native.TransportOutcome.failure(
      native.TransportFailure(message: _message(error)),
    );
  }
};

String _message(Object error) {
  try {
    final text = error.toString();
    return text.isEmpty ? 'transport error' : text;
  } catch (_) {
    return 'transport error';
  }
}

void _refusePlaintext(native.WalletConfig config, bool allowInsecureHttp) {
  if (allowInsecureHttp) return;
  for (final (name, url) in [
    ('rpcUrl', config.rpcUrl),
    ('indexerUrl', config.indexerUrl),
    ('proverUrl', config.proverUrl),
  ]) {
    if (!isSecureUrl(url)) {
      throw ArgumentError.value(
        _redactUrl(url),
        name,
        'plaintext http is refused off loopback unless allowInsecureHttp is set',
      );
    }
  }
}

String _redactUrl(String url) {
  final uri = Uri.tryParse(url);
  if (uri == null || uri.queryParameters.isEmpty) return url;
  return uri
      .replace(
        queryParameters: {
          for (final key in uri.queryParameters.keys) key: 'redacted',
        },
      )
      .toString();
}

final class _NativeBackend implements WalletBackend {
  const _NativeBackend();

  @override
  Future<Uint8List> derivationMessage(String solanaPubkey) =>
      native.derivationMessage(solanaPubkey: solanaPubkey);

  @override
  Future<native.Wallet> open(
    native.WalletConfig config,
    String solanaPubkey,
    Uint8List derivationSignature,
    NativeTransport transport,
  ) => native.Wallet.open(
    config: config,
    solanaPubkey: solanaPubkey,
    derivationSignature: derivationSignature,
    transport: transport,
  );

  @override
  Future<native.Wallet> openWithKeys(
    native.WalletConfig config,
    String solanaPubkey,
    native.WalletKeys keys,
    NativeTransport transport,
  ) => native.Wallet.openWithKeys(
    config: config,
    solanaPubkey: solanaPubkey,
    keys: keys,
    transport: transport,
  );
}
