//! Minimal stateful private wallet over `spr-client` and `spr-transaction`.
//!
//! [`Wallet`] owns only state that must survive between calls: owner identity
//! and shielded keys, a configured [`spr_client::SprClient`], discovered SPL
//! asset registrations, and wallet-local pending transaction reservations.

mod asset;
mod checkpoint;
mod error;
mod keys;
mod pending;
mod prepare;
mod scan;
mod submit;
mod wallet;

#[cfg(test)]
mod tests;

pub use checkpoint::ExportedCheckpoint;
pub use error::WalletError;
pub use keys::{derivation_message, WalletKeys};
pub use pending::{
    DepositAmount, Operation, Payment, PendingId, PendingStatus, PendingTransaction,
    PreparedTransaction, ReconcileTarget, TransactionOutcome,
};
pub use prepare::{DepositInstructions, RegistrationStatus};
pub use scan::{Balance, ScanResult};
pub use spr_client::user_registry::RegisteredAddress;
pub use spr_keypair::ShieldedAddress;
pub use spr_transaction::{HistoryEntry, HistoryKind, SOL_MINT};
pub use wallet::Wallet;
