# spr_mobile

Flutter bindings for [`spr-wallet`](../../crates/spr-wallet), generated with `flutter_rust_bridge` and built via `cargokit`.

## Usage

```dart
import 'package:spr_mobile/spr_mobile.dart';

await initSprMobile();

final wallet = await SprWallet.open(
  config: const WalletConfig(
    rpcUrl: 'https://api.devnet.solana.com',
    indexerUrl: 'https://indexer.example',
    proverUrl: 'https://prover.example',
    proverTeeNetwork: ProverTeeNetwork.devnet,
  ),
  signer: mySolanaSigner,
);

final snapshot = await wallet.scan();
final outcome = await wallet.deposit(BigInt.from(1000000));
await wallet.close();
```

## Regenerating Bindings

```bash
cd bindings/flutter
flutter pub get
flutter_rust_bridge_codegen generate
flutter analyze && flutter test
```
