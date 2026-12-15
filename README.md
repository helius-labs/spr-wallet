# spr-wallet

Minimal stateful shielded wallet over the [Zolana Rust SDK](https://github.com/helius-labs/privacy-rings) (`spr-client` and `spr-transaction`), with first-class bindings for **Swift**, **Kotlin**, and **Flutter**.

## Workspace Layout

| Path | Description |
| --- | --- |
| [`crates/spr-wallet`](crates/spr-wallet) | Core stateful Rust wallet (`Wallet<R, I>`). Owns shielded keys, owner identity, configured `SprClient`, discovered SPL asset registry, and wallet-local pending input reservations. |
| [`bindings/uniffi`](bindings/uniffi) | Swift (iOS/macOS) and Kotlin (Android/JVM) bindings generated with UniFFI. Runs blocking wallet calls on worker threads and routes all HTTP traffic through a foreign `SprTransport` callback. |
| [`bindings/flutter`](bindings/flutter) | Flutter plugin (`spr_mobile`) backed by `flutter_rust_bridge` and `cargokit`, exposing an idiomatic Dart `SprWallet` over `crates/spr-wallet`. |

## Core Wallet Design

`spr-wallet` delegates cryptography, UTXO decryption, selection, proof requests, attestation checks, transaction sizing, and RPC/indexer polling directly to `spr-client` and `spr-transaction`:

- **Single scan entrypoint** (`scan()`) returning balances, spend limits, activity history, spendable UTXOs, and unresolved asset IDs from one indexer pass.
- **Explicit 6-state transaction lifecycle** (`Prepared -> Submitting -> Submitted -> Confirmed -> Indexed | Failed | Cancelled`) with wallet-local `PendingId` handles, immutable `PreparedTransaction` messages, and reservation protection against double selection.
- **External signing only**: the Solana private signing key never enters the wallet. Every `prepare_*` call returns an unsigned Solana v1 message for external signing (`submit` or `signed_transaction` + `reconcile`).
- **Safe recovery**: unknown submission outcomes remain unknown until explicitly reconciled; blockhash expiry alone never marks a payment failed.

## Quick Verification

```bash
# Rust workspace (wallet + UniFFI + Flutter Rust bridge)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --lib --tests

# Swift bindings (macOS)
bindings/uniffi/scripts/test-swift.sh

# Kotlin bindings (JVM)
bindings/uniffi/scripts/test-kotlin.sh

# Flutter plugin
cd bindings/flutter && flutter pub get && flutter analyze && flutter test
```

## License

Apache-2.0 — see [LICENSE](LICENSE).
