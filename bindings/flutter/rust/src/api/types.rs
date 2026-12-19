//! Dart boundary records, enums, and typed conversions over `spr-wallet`.

use std::{collections::HashMap, fmt, str::FromStr};

use solana_pubkey::Pubkey;
use solana_signature::Signature;
use spr_client::SPP_SUPPORTED_SHAPES;
use spr_wallet::{HistoryEntry, HistoryKind, SOL_MINT};

use crate::api::error::WalletError;

/// Endpoints and defaults used to open a [`Wallet`](crate::api::Wallet).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletConfig {
    pub rpc_url: String,
    pub indexer_url: String,
    pub prover_url: String,
    pub prover_tee_network: Option<ProverTeeNetwork>,
    pub prover_wire: Option<ProverWire>,
    pub max_spend_inputs: Option<u32>,
    pub priority_fee_lamports: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProverTeeNetwork {
    Mainnet,
    Devnet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProverWire {
    V1,
    V2,
}

#[derive(Clone, PartialEq, Eq)]
pub struct WalletKeys {
    pub owner: String,
    pub viewing_private_key: Vec<u8>,
    pub viewing_public_key: Vec<u8>,
    pub nullifier_private_key: Vec<u8>,
    pub nullifier_public_key: Vec<u8>,
    pub retired_viewing_private_keys: Vec<Vec<u8>>,
}

impl fmt::Debug for WalletKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WalletKeys")
            .field("owner", &self.owner)
            .field("viewing_private_key", &"<redacted>")
            .field("viewing_public_key", &self.viewing_public_key)
            .field("nullifier_private_key", &"<redacted>")
            .field("nullifier_public_key", &self.nullifier_public_key)
            .field(
                "retired_viewing_private_keys",
                &format!("<{} redacted>", self.retired_viewing_private_keys.len()),
            )
            .finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationStatus {
    NotRegistered,
    Registered { merging_enabled: bool },
    Conflict,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportRequest {
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub max_response_bytes: Option<u32>,
    pub timeout_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

/// Why the Dart transport has no response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportFailure {
    pub message: String,
    /// `Some` when the response status arrived and the body could not be read.
    pub status: Option<u16>,
}

/// Complete snapshot returned by [`Wallet::scan`](crate::api::Wallet::scan).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanResult {
    pub balances: Vec<TokenBalance>,
    pub activity: Vec<ActivityEntry>,
    pub spendable_utxos: Vec<SpendableUtxo>,
    pub unresolved_asset_ids: Vec<u64>,
    pub unresolved_mints: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TokenBalance {
    pub mint: Option<String>,
    pub amount: u64,
    pub utxos: u64,
    pub reserved: u64,
    pub limits: Vec<SpendLimit>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendLimit {
    pub outputs: u64,
    pub amount: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivityKind {
    Deposit,
    Received,
    Sent,
    Withdrawal,
    SelfTransfer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityEntry {
    pub kind: ActivityKind,
    pub mint: Option<String>,
    pub amount: u64,
    pub signature: String,
    pub slot: u64,
    pub recipients: Vec<String>,
    pub index: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpendableUtxo {
    pub id: String,
    pub mint: Option<String>,
    pub amount: u64,
    pub tree_id: u16,
    pub mergeable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    Registration {
        enable_merging: bool,
    },
    Merging {
        enabled: bool,
    },
    Deposit {
        mint: Option<String>,
        amount: u64,
        creates_spl_interface: bool,
    },
    Spend {
        mint: Option<String>,
        payments: Vec<Payment>,
        created_token_accounts: Vec<String>,
    },
    Merge {
        mint: Option<String>,
        amount: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payment {
    Private { recipient: String, amount: u64 },
    Public { recipient: String, amount: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransactionSignature {
    pub signer: String,
    pub signature: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionOutcome {
    Confirmed { signature: String, slot: u64 },
    Indexed { signature: String, slot: u64 },
    PendingIndexing { signature: String, slot: u64 },
    Unknown { signature: String, reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingStatus {
    Prepared,
    External,
    Submitted { signature: String },
    Confirmed { signature: String, slot: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingTransaction {
    pub id: String,
    pub operation: Operation,
    pub reserved_nullifiers: Vec<Vec<u8>>,
    pub last_valid_block_height: u64,
    pub status: PendingStatus,
}

pub(crate) fn parse_pending_id(value: &str) -> Result<spr_wallet::PendingId, WalletError> {
    spr_wallet::PendingId::from_str(value).map_err(WalletError::from)
}

pub(crate) fn mint_name(mint: &Pubkey) -> Option<String> {
    (*mint != SOL_MINT).then(|| mint.to_string())
}

pub(crate) fn parse_pubkey(value: &str) -> Result<Pubkey, WalletError> {
    Pubkey::from_str(value).map_err(|_| WalletError::InvalidPubkey {
        value: value.to_string(),
    })
}

pub(crate) fn parse_opt_pubkey(value: Option<String>) -> Result<Option<Pubkey>, WalletError> {
    value.as_deref().map(parse_pubkey).transpose()
}

pub(crate) fn parse_signature_bytes(bytes: &[u8]) -> Result<Signature, WalletError> {
    <[u8; 64]>::try_from(bytes)
        .map(Signature::from)
        .map_err(|_| WalletError::SignatureInvalid)
}

pub(crate) fn parse_signature_str(value: &str) -> Result<Signature, WalletError> {
    Signature::from_str(value).map_err(|_| WalletError::SignatureInvalid)
}

impl TryFrom<WalletKeys> for spr_wallet::WalletKeys {
    type Error = WalletError;

    fn try_from(keys: WalletKeys) -> Result<Self, Self::Error> {
        Ok(Self {
            owner: parse_pubkey(&keys.owner).map_err(|_| WalletError::InvalidWalletKeys)?,
            viewing_private_key: keys
                .viewing_private_key
                .try_into()
                .map_err(|_| WalletError::InvalidWalletKeys)?,
            viewing_public_key: keys
                .viewing_public_key
                .try_into()
                .map_err(|_| WalletError::InvalidWalletKeys)?,
            nullifier_private_key: keys
                .nullifier_private_key
                .try_into()
                .map_err(|_| WalletError::InvalidWalletKeys)?,
            nullifier_public_key: keys
                .nullifier_public_key
                .try_into()
                .map_err(|_| WalletError::InvalidWalletKeys)?,
            retired_viewing_private_keys: keys
                .retired_viewing_private_keys
                .into_iter()
                .map(|raw| raw.try_into().map_err(|_| WalletError::InvalidWalletKeys))
                .collect::<Result<Vec<_>, _>>()?,
        })
    }
}

impl From<spr_wallet::WalletKeys> for WalletKeys {
    fn from(keys: spr_wallet::WalletKeys) -> Self {
        Self {
            owner: keys.owner.to_string(),
            viewing_private_key: keys.viewing_private_key.to_vec(),
            viewing_public_key: keys.viewing_public_key.to_vec(),
            nullifier_private_key: keys.nullifier_private_key.to_vec(),
            nullifier_public_key: keys.nullifier_public_key.to_vec(),
            retired_viewing_private_keys: keys
                .retired_viewing_private_keys
                .iter()
                .map(|raw| raw.to_vec())
                .collect(),
        }
    }
}

impl From<spr_wallet::RegistrationStatus> for RegistrationStatus {
    fn from(status: spr_wallet::RegistrationStatus) -> Self {
        match status {
            spr_wallet::RegistrationStatus::NotRegistered => Self::NotRegistered,
            spr_wallet::RegistrationStatus::Registered { merging_enabled } => {
                Self::Registered { merging_enabled }
            }
            spr_wallet::RegistrationStatus::Conflict => Self::Conflict,
        }
    }
}

impl TryFrom<Payment> for spr_wallet::Payment {
    type Error = WalletError;

    fn try_from(payment: Payment) -> Result<Self, Self::Error> {
        Ok(match payment {
            Payment::Private { recipient, amount } => Self::Private {
                recipient: parse_pubkey(&recipient)?,
                amount,
            },
            Payment::Public { recipient, amount } => Self::Public {
                recipient: parse_pubkey(&recipient)?,
                amount,
            },
        })
    }
}

impl From<&spr_wallet::Payment> for Payment {
    fn from(payment: &spr_wallet::Payment) -> Self {
        match *payment {
            spr_wallet::Payment::Private { recipient, amount } => Self::Private {
                recipient: recipient.to_string(),
                amount,
            },
            // Not reachable through this binding, which pays accounts only.
            spr_wallet::Payment::Shielded { recipient, amount } => Self::Private {
                recipient: recipient.to_string(),
                amount,
            },
            spr_wallet::Payment::Public { recipient, amount } => Self::Public {
                recipient: recipient.to_string(),
                amount,
            },
        }
    }
}

impl From<&spr_wallet::Operation> for Operation {
    fn from(operation: &spr_wallet::Operation) -> Self {
        match operation {
            spr_wallet::Operation::Registration { enable_merging } => Self::Registration {
                enable_merging: *enable_merging,
            },
            spr_wallet::Operation::Merging { enabled } => Self::Merging { enabled: *enabled },
            // This binding deposits one asset of the wallet's own, so the
            // first entry is the whole deposit.
            spr_wallet::Operation::Deposit {
                deposits,
                created_spl_interfaces,
                ..
            } => Self::Deposit {
                mint: deposits
                    .first()
                    .and_then(|deposit| deposit.mint.as_ref())
                    .and_then(mint_name),
                amount: deposits.first().map_or(0, |deposit| deposit.amount),
                creates_spl_interface: !created_spl_interfaces.is_empty(),
            },
            spr_wallet::Operation::Spend {
                mint,
                payments,
                created_token_accounts,
            } => Self::Spend {
                mint: mint_name(mint),
                payments: payments.iter().map(Payment::from).collect(),
                created_token_accounts: created_token_accounts
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            },
            spr_wallet::Operation::Merge { mint, amount } => Self::Merge {
                mint: mint_name(mint),
                amount: *amount,
            },
        }
    }
}

impl From<spr_wallet::TransactionOutcome> for TransactionOutcome {
    fn from(outcome: spr_wallet::TransactionOutcome) -> Self {
        match outcome {
            spr_wallet::TransactionOutcome::Confirmed { signature, slot } => Self::Confirmed {
                signature: signature.to_string(),
                slot,
            },
            spr_wallet::TransactionOutcome::Indexed { signature, slot } => Self::Indexed {
                signature: signature.to_string(),
                slot,
            },
            spr_wallet::TransactionOutcome::PendingIndexing { signature, slot } => {
                Self::PendingIndexing {
                    signature: signature.to_string(),
                    slot,
                }
            }
            spr_wallet::TransactionOutcome::Unknown { signature, reason } => Self::Unknown {
                signature: signature.to_string(),
                reason,
            },
        }
    }
}

impl From<spr_wallet::PendingStatus> for PendingStatus {
    fn from(status: spr_wallet::PendingStatus) -> Self {
        match status {
            spr_wallet::PendingStatus::Prepared => Self::Prepared,
            spr_wallet::PendingStatus::External => Self::External,
            spr_wallet::PendingStatus::Submitted { signature } => Self::Submitted {
                signature: signature.to_string(),
            },
            spr_wallet::PendingStatus::Confirmed { signature, slot } => Self::Confirmed {
                signature: signature.to_string(),
                slot,
            },
        }
    }
}

impl From<spr_wallet::PendingTransaction> for PendingTransaction {
    fn from(tx: spr_wallet::PendingTransaction) -> Self {
        Self {
            id: tx.id.to_string(),
            operation: Operation::from(&tx.operation),
            reserved_nullifiers: tx
                .reserved_nullifiers
                .into_iter()
                .map(|nf| nf.to_vec())
                .collect(),
            last_valid_block_height: tx.last_valid_block_height,
            status: tx.status.into(),
        }
    }
}

impl From<HistoryKind> for ActivityKind {
    fn from(kind: HistoryKind) -> Self {
        match kind {
            HistoryKind::Deposit => Self::Deposit,
            HistoryKind::Received => Self::Received,
            HistoryKind::Sent => Self::Sent,
            HistoryKind::Withdrawal => Self::Withdrawal,
            HistoryKind::SelfTransfer => Self::SelfTransfer,
        }
    }
}

impl From<spr_wallet::ScanResult> for ScanResult {
    fn from(scan: spr_wallet::ScanResult) -> Self {
        let mut widths: Vec<usize> = SPP_SUPPORTED_SHAPES
            .iter()
            .map(|shape| shape.n_outputs())
            .collect();
        widths.sort_unstable();
        widths.dedup();

        let balances = scan
            .balances()
            .into_iter()
            .map(|balance| TokenBalance {
                mint: mint_name(&balance.mint),
                amount: balance.amount,
                utxos: balance.utxo_count as u64,
                reserved: balance.reserved,
                limits: widths
                    .iter()
                    .map(|&outputs| SpendLimit {
                        outputs: outputs as u64,
                        amount: scan.max_spendable(balance.mint, outputs.saturating_sub(1)),
                    })
                    .collect(),
            })
            .collect();

        let outgoing_recipients = scan.outgoing_recipients_by_signature();
        let registry = scan.asset_registry();
        let activity = scan
            .activity()
            .into_iter()
            .map(|entry: HistoryEntry| {
                let outgoing = matches!(entry.kind, HistoryKind::Sent | HistoryKind::Withdrawal);
                let recipients = if outgoing {
                    let mut list: Vec<String> = outgoing_recipients
                        .get(&entry.tx_signature)
                        .map(|addrs| addrs.iter().map(ToString::to_string).collect())
                        .unwrap_or_default();
                    list.sort();
                    list
                } else {
                    Vec::new()
                };
                ActivityEntry {
                    kind: entry.kind.into(),
                    mint: mint_name(&entry.mint),
                    amount: entry.amount,
                    signature: entry.tx_signature.to_string(),
                    slot: entry.slot,
                    recipients,
                    index: registry.asset_id(&entry.mint).unwrap_or(0),
                }
            })
            .collect();

        let spendable_utxos = scan
            .spendable_utxos()
            .into_iter()
            .map(|utxo| SpendableUtxo {
                id: hex::encode(utxo.utxo_hash),
                mint: mint_name(&utxo.utxo.asset.asset),
                amount: utxo.utxo.amount,
                tree_id: utxo.tree_id(),
                mergeable: utxo.is_plain(),
            })
            .collect();

        Self {
            balances,
            activity,
            spendable_utxos,
            unresolved_asset_ids: scan.unresolved_asset_ids().iter().copied().collect(),
            unresolved_mints: scan
                .unresolved_mints()
                .iter()
                .map(ToString::to_string)
                .collect(),
        }
    }
}
