//! Flutter Rust Bridge surface over [`spr_wallet::Wallet`].

pub mod error;
pub mod transport;
pub mod types;
pub mod wallet;

pub use error::WalletError;
pub use transport::TransportOutcome;
pub use types::*;
pub use wallet::{derivation_message, init_app, sdk_version, PreparedTransaction, Wallet};
