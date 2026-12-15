/// Test helpers for opening [SprWallet] over a fake native wallet backend.
library;

export 'src/rust/api/transport.dart'
    show TransportOutcome, TransportOutcome_Failure, TransportOutcome_Response;
export 'src/rust/api/types.dart' show TransportFailure;
export 'src/rust/api/wallet.dart' show Wallet;
export 'src/wallet.dart' show NativeTransport, WalletBackend;
