use std::{
    collections::{HashMap, HashSet},
    fmt,
    str::FromStr,
};

use sha2::{Digest, Sha256};
use solana_message::VersionedMessage;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_transaction::versioned::VersionedTransaction;
use spr_client::{BlockingIndexer, BlockingRpc, UnsignedMessage};
use spr_keypair::{PublicKey, ShieldedAddress, SHIELDED_ADDRESS_LEN};
use wincode::{config::DefaultConfig, SchemaRead, SchemaWrite};

use crate::{
    asset::AssetCache, checkpoint::ScanCheckpoint, error::WalletError, prepare::check_v1_size,
    wallet::Wallet,
};

const JOURNAL_MAGIC: [u8; 4] = *b"SPRJ";
const JOURNAL_VERSION: u8 = 1;
/// The SHA-256 of the payload, kept before it. A journal that was damaged
/// where it was stored and still decodes would restore another signature or
/// other reservations than the wallet held; with the digest it is refused.
/// It catches damage, not a party that rewrites the bytes and recomputes it.
const JOURNAL_DIGEST_LEN: usize = 32;
const MAX_JOURNAL_BYTES: usize = 1024 * 1024;

/// Opaque wallet-local identifier for a pending transaction.
///
/// Includes the creating wallet's unique id so a handle from another wallet
/// never matches this wallet's pending map.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PendingId {
    wallet: u64,
    seq: u64,
}

impl fmt::Display for PendingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.wallet, self.seq)
    }
}

impl FromStr for PendingId {
    type Err = WalletError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (wallet, seq) = value
            .split_once(':')
            .ok_or(WalletError::UnknownPendingTransaction)?;
        let wallet = wallet
            .parse::<u64>()
            .map_err(|_| WalletError::UnknownPendingTransaction)?;
        let seq = seq
            .parse::<u64>()
            .map_err(|_| WalletError::UnknownPendingTransaction)?;
        if wallet == 0 || seq == 0 {
            return Err(WalletError::UnknownPendingTransaction);
        }
        Ok(Self { wallet, seq })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payment {
    /// A private payment to the shielded address the user registry publishes
    /// for the account `recipient`.
    Private {
        recipient: Pubkey,
        amount: u64,
    },
    /// A private payment to a shielded address taken as given: pasted,
    /// scanned, or kept in an address book. The user registry is not asked,
    /// so the address's account needs no registration, and nothing here
    /// checks that the address is still the one its owner reads.
    Shielded {
        recipient: ShieldedAddress,
        amount: u64,
    },
    Public {
        recipient: Pubkey,
        amount: u64,
    },
}

impl Payment {
    /// The Solana account the payment names. A shielded address is paid
    /// whole and names none.
    pub fn recipient(&self) -> Option<Pubkey> {
        match *self {
            Self::Private { recipient, .. } | Self::Public { recipient, .. } => Some(recipient),
            Self::Shielded { .. } => None,
        }
    }

    pub fn amount(&self) -> u64 {
        match *self {
            Self::Private { amount, .. }
            | Self::Shielded { amount, .. }
            | Self::Public { amount, .. } => amount,
        }
    }
}

/// One asset of a deposit: `amount` of `mint` in base units, SOL when `mint`
/// is `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepositAmount {
    pub mint: Option<Pubkey>,
    pub amount: u64,
}

impl DepositAmount {
    pub fn new(mint: Option<Pubkey>, amount: u64) -> Self {
        Self { mint, amount }
    }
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
        /// Whose public funds are deposited. It signs the transaction.
        depositor: Pubkey,
        /// One entry per asset, in the order asked for.
        deposits: Vec<DepositAmount>,
        /// The mints whose pool interface the depositor creates first.
        created_spl_interfaces: Vec<Pubkey>,
    },
    Spend {
        mint: Pubkey,
        payments: Vec<Payment>,
        created_token_accounts: Vec<Pubkey>,
    },
    Merge {
        mint: Pubkey,
        amount: u64,
    },
}

impl Operation {
    pub(crate) fn needs_indexing(&self) -> bool {
        !matches!(self, Self::Registration { .. } | Self::Merging { .. })
    }
}

/// Immutable unsigned v1 Solana transaction prepared by [`Wallet`].
#[derive(Clone, Debug)]
pub struct PreparedTransaction {
    id: PendingId,
    operation: Operation,
    message: VersionedMessage,
    last_valid_block_height: u64,
}

impl PreparedTransaction {
    pub(crate) fn new(id: PendingId, operation: Operation, unsigned: UnsignedMessage) -> Self {
        Self {
            id,
            operation,
            message: unsigned.message,
            last_valid_block_height: unsigned.last_valid_block_height,
        }
    }

    pub fn id(&self) -> PendingId {
        self.id
    }

    pub fn operation(&self) -> &Operation {
        &self.operation
    }

    pub fn message(&self) -> &VersionedMessage {
        &self.message
    }

    pub fn message_bytes(&self) -> Vec<u8> {
        self.message.serialize()
    }

    /// Required signers in signature order. The first signer is the fee payer.
    pub fn signers(&self) -> &[Pubkey] {
        signer_keys(&self.message)
    }

    pub fn fee_payer(&self) -> Pubkey {
        self.signers()[0]
    }

    pub fn last_valid_block_height(&self) -> u64 {
        self.last_valid_block_height
    }

    pub fn priority_fee_lamports(&self) -> u64 {
        match &self.message {
            VersionedMessage::V1(message) => message.config.priority_fee.unwrap_or(0),
            _ => 0,
        }
    }
}

/// Target inspected by [`Wallet::reconcile`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReconcileTarget {
    Pending(PendingId),
    External {
        id: PendingId,
        signature: Signature,
    },
    Signature {
        signature: Signature,
        last_valid_block_height: Option<u64>,
        needs_indexing: bool,
    },
}

impl From<PendingId> for ReconcileTarget {
    fn from(id: PendingId) -> Self {
        Self::Pending(id)
    }
}

/// Outcome of [`Wallet::submit`] or [`Wallet::reconcile`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionOutcome {
    /// Confirmed on Solana for a transaction with no shielded-pool indexer events.
    Confirmed { signature: Signature, slot: u64 },
    /// Confirmed on Solana and persisted by the shielded-pool indexer.
    Indexed { signature: Signature, slot: u64 },
    /// Confirmed on Solana, awaiting indexer persistence. Reserved inputs stay held.
    PendingIndexing { signature: Signature, slot: u64 },
    /// Not confirmed in RPC history (even if expired). Reserved inputs stay held.
    Unknown {
        signature: Signature,
        reason: String,
    },
}

impl TransactionOutcome {
    pub fn signature(&self) -> Signature {
        match *self {
            Self::Confirmed { signature, .. }
            | Self::Indexed { signature, .. }
            | Self::PendingIndexing { signature, .. }
            | Self::Unknown { signature, .. } => signature,
        }
    }

    pub fn is_final(&self) -> bool {
        matches!(self, Self::Confirmed { .. } | Self::Indexed { .. })
    }
}

/// Lifecycle phase of an active pending transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingStatus {
    /// Prepared locally and not yet submitted or exported.
    Prepared,
    /// Exported without the fee payer's signature for external/sponsored broadcast.
    External,
    /// Submitted (or currently in flight) under `signature`.
    Submitted { signature: Signature },
    /// Confirmed on Solana at `slot`, awaiting shielded-pool indexer persistence.
    Confirmed { signature: Signature, slot: u64 },
}

/// Live snapshot of one active pending transaction held by [`Wallet`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingTransaction {
    pub id: PendingId,
    pub operation: Operation,
    pub reserved_nullifiers: Vec<[u8; 32]>,
    pub last_valid_block_height: u64,
    pub status: PendingStatus,
}

#[derive(SchemaRead, SchemaWrite)]
struct JournalV1 {
    owner: [u8; 32],
    entries: Vec<JournalEntryV1>,
}

#[derive(SchemaRead, SchemaWrite)]
struct JournalEntryV1 {
    operation: JournalOperationV1,
    reserved_nullifiers: Vec<[u8; 32]>,
    last_valid_block_height: u64,
    prepared_slot: u64,
    status: JournalStatusV1,
}

#[derive(SchemaRead, SchemaWrite)]
enum JournalPaymentV1 {
    Private {
        recipient: [u8; 32],
        amount: u64,
    },
    Public {
        recipient: [u8; 32],
        amount: u64,
    },
    Shielded {
        recipient: [u8; SHIELDED_ADDRESS_LEN],
        amount: u64,
    },
}

#[derive(SchemaRead, SchemaWrite)]
struct JournalDepositV1 {
    /// `None` for SOL.
    mint: Option<[u8; 32]>,
    amount: u64,
}

#[derive(SchemaRead, SchemaWrite)]
enum JournalOperationV1 {
    Registration {
        enable_merging: bool,
    },
    Merging {
        enabled: bool,
    },
    Deposit {
        depositor: [u8; 32],
        deposits: Vec<JournalDepositV1>,
        created_spl_interfaces: Vec<[u8; 32]>,
    },
    Spend {
        mint: [u8; 32],
        payments: Vec<JournalPaymentV1>,
        created_token_accounts: Vec<[u8; 32]>,
    },
    Merge {
        mint: [u8; 32],
        amount: u64,
    },
}

#[derive(SchemaRead, SchemaWrite)]
enum JournalStatusV1 {
    External { message: Vec<u8> },
    Submitted { signature: [u8; 64] },
    Confirmed { signature: [u8; 64], slot: u64 },
}

/// Wallet-owned mutable state guarded by a single mutex (never held across I/O).
#[derive(Default)]
pub(crate) struct WalletState {
    pub assets: AssetCache,
    pub scan_checkpoint: Option<ScanCheckpoint>,
    next_seq: u64,
    pub settled_epoch: u64,
    pub pending: HashMap<PendingId, PendingEntry>,
}

pub(crate) struct PendingEntry {
    pub operation: Option<Operation>,
    pub needs_indexing: bool,
    pub spends: Vec<[u8; 32]>,
    pub last_valid_block_height: u64,
    /// A slot read once the transaction was built and before it was handed
    /// out. It cannot be on chain before this slot, since nobody had signed
    /// it: where a search for it among an address's transactions stops.
    pub prepared_slot: u64,
    pub state: PendingState,
}

pub(crate) enum PendingState {
    Preparing,
    Prepared { message: VersionedMessage },
    Submitting { signature: Signature },
    External { message: VersionedMessage },
    Submitted { signature: Signature },
    Confirmed { signature: Signature, slot: u64 },
}

impl PendingEntry {
    fn snapshot_status(&self) -> Option<PendingStatus> {
        Some(match &self.state {
            PendingState::Preparing => return None,
            PendingState::Prepared { .. } => PendingStatus::Prepared,
            PendingState::External { .. } => PendingStatus::External,
            PendingState::Submitting { signature } | PendingState::Submitted { signature } => {
                PendingStatus::Submitted {
                    signature: *signature,
                }
            }
            PendingState::Confirmed { signature, slot } => PendingStatus::Confirmed {
                signature: *signature,
                slot: *slot,
            },
        })
    }

    fn journal_status(&self) -> Option<JournalStatusV1> {
        Some(match &self.state {
            PendingState::Preparing | PendingState::Prepared { .. } => return None,
            PendingState::External { message } => JournalStatusV1::External {
                message: message.serialize(),
            },
            PendingState::Submitting { signature } | PendingState::Submitted { signature } => {
                JournalStatusV1::Submitted {
                    signature: *signature.as_array(),
                }
            }
            PendingState::Confirmed { signature, slot } => JournalStatusV1::Confirmed {
                signature: *signature.as_array(),
                slot: *slot,
            },
        })
    }

    pub(crate) fn tracked_signature(&self) -> Option<Signature> {
        match self.state {
            PendingState::Submitting { signature }
            | PendingState::Submitted { signature }
            | PendingState::Confirmed { signature, .. } => Some(signature),
            PendingState::Preparing
            | PendingState::Prepared { .. }
            | PendingState::External { .. } => None,
        }
    }
}

impl WalletState {
    pub(crate) fn settle(&mut self, id: PendingId) {
        if self.pending.remove(&id).is_some() {
            self.settled_epoch = self.settled_epoch.wrapping_add(1);
        }
    }

    pub(crate) fn reserved_nullifiers(&self) -> HashSet<[u8; 32]> {
        self.pending
            .values()
            .flat_map(|entry| entry.spends.iter().copied())
            .collect()
    }

    pub(crate) fn insert_prepared(
        &mut self,
        wallet: u64,
        operation: Operation,
        unsigned: UnsignedMessage,
        prepared_slot: u64,
    ) -> PreparedTransaction {
        let id = self.begin_preparing(wallet, Vec::new());
        self.finish_preparing(id, operation, unsigned, prepared_slot)
    }

    pub(crate) fn begin_preparing(&mut self, wallet: u64, spends: Vec<[u8; 32]>) -> PendingId {
        self.next_seq += 1;
        let id = PendingId {
            wallet,
            seq: self.next_seq,
        };
        self.pending.insert(
            id,
            PendingEntry {
                operation: None,
                needs_indexing: true,
                spends,
                last_valid_block_height: 0,
                prepared_slot: 0,
                state: PendingState::Preparing,
            },
        );
        id
    }

    pub(crate) fn finish_preparing(
        &mut self,
        id: PendingId,
        operation: Operation,
        unsigned: UnsignedMessage,
        prepared_slot: u64,
    ) -> PreparedTransaction {
        let entry = self.pending.get_mut(&id).expect("preparing entry exists");
        entry.needs_indexing = operation.needs_indexing();
        entry.last_valid_block_height = unsigned.last_valid_block_height;
        entry.prepared_slot = prepared_slot;
        entry.operation = Some(operation.clone());
        entry.state = PendingState::Prepared {
            message: unsigned.message.clone(),
        };
        PreparedTransaction::new(id, operation, unsigned)
    }
}

/// Drops a `Preparing` reservation if preparation fails or unwinds.
pub(crate) struct PreparingGuard<'a, R, I> {
    wallet: &'a Wallet<R, I>,
    id: Option<PendingId>,
}

impl<'a, R, I> PreparingGuard<'a, R, I> {
    pub(crate) fn new(wallet: &'a Wallet<R, I>, id: PendingId) -> Self {
        Self {
            wallet,
            id: Some(id),
        }
    }

    pub(crate) fn disarm(mut self) -> PendingId {
        self.id.take().expect("guard not disarmed")
    }
}

impl<R, I> Drop for PreparingGuard<'_, R, I> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            self.wallet.state().pending.remove(&id);
        }
    }
}

/// Transitions `Submitting -> Submitted` on error or unwind so reserved inputs
/// remain held until reconciled.
pub(crate) struct SubmittingGuard<'a, R, I> {
    wallet: &'a Wallet<R, I>,
    pending: Option<(PendingId, Signature)>,
}

impl<'a, R, I> SubmittingGuard<'a, R, I> {
    pub(crate) fn new(wallet: &'a Wallet<R, I>, id: PendingId, signature: Signature) -> Self {
        Self {
            wallet,
            pending: Some((id, signature)),
        }
    }

    pub(crate) fn disarm(mut self) {
        self.pending = None;
    }
}

impl<R, I> Drop for SubmittingGuard<'_, R, I> {
    fn drop(&mut self) {
        if let Some((id, signature)) = self.pending.take() {
            if let Some(entry) = self.wallet.state().pending.get_mut(&id) {
                if matches!(entry.state, PendingState::Submitting { .. }) {
                    entry.state = PendingState::Submitted { signature };
                }
            }
        }
    }
}

impl<R: BlockingRpc, I: BlockingIndexer> Wallet<R, I> {
    /// Snapshot every active pending transaction held by this wallet, ordered
    /// by creation sequence.
    pub fn pending_transactions(&self) -> Vec<PendingTransaction> {
        let state = self.state();
        let mut entries: Vec<(u64, PendingTransaction)> = state
            .pending
            .iter()
            .filter_map(|(&id, entry)| {
                let status = entry.snapshot_status()?;
                let operation = entry.operation.clone()?;
                Some((
                    id.seq,
                    PendingTransaction {
                        id,
                        operation,
                        reserved_nullifiers: entry.spends.clone(),
                        last_valid_block_height: entry.last_valid_block_height,
                        status,
                    },
                ))
            })
            .collect();
        entries.sort_by_key(|(seq, _)| *seq);
        entries.into_iter().map(|(_, tx)| tx).collect()
    }

    /// Export a versioned, owner-bound binary journal of active post-prepare
    /// pending transactions (`External`, `Submitted`/`Submitting`, `Confirmed`)
    /// for durable persistence across process restarts. Unsent `Prepared`
    /// drafts are omitted because they cannot land on chain.
    pub fn export_pending(&self) -> Vec<u8> {
        let state = self.state();
        let mut items: Vec<(u64, JournalEntryV1)> = state
            .pending
            .iter()
            .filter_map(|(&id, entry)| {
                let status = entry.journal_status()?;
                let operation = entry.operation.as_ref()?;
                Some((
                    id.seq,
                    JournalEntryV1 {
                        operation: JournalOperationV1::from(operation),
                        reserved_nullifiers: entry.spends.clone(),
                        last_valid_block_height: entry.last_valid_block_height,
                        prepared_slot: entry.prepared_slot,
                        status,
                    },
                ))
            })
            .collect();
        items.sort_by_key(|(seq, _)| *seq);
        let journal = JournalV1 {
            owner: self.owner.to_bytes(),
            entries: items.into_iter().map(|(_, entry)| entry).collect(),
        };
        let payload = wincode::serialize(&journal).expect("journal serialization is infallible");
        let mut out =
            Vec::with_capacity(JOURNAL_MAGIC.len() + 1 + JOURNAL_DIGEST_LEN + payload.len());
        out.extend_from_slice(&JOURNAL_MAGIC);
        out.push(JOURNAL_VERSION);
        out.extend_from_slice(&Sha256::digest(&payload));
        out.extend_from_slice(&payload);
        out
    }

    /// Restore previously exported pending transactions from
    /// [`Self::export_pending`] bytes into this wallet.
    ///
    /// Validates the journal header, version, owner binding, operation
    /// invariants, message encodings, and non-overlapping reservations
    /// atomically before inserting anything. Returns the newly assigned
    /// session [`PendingId`]s in journal order.
    pub fn restore_pending(&self, bytes: &[u8]) -> Result<Vec<PendingId>, WalletError> {
        let header = JOURNAL_MAGIC.len() + 1;
        if bytes.len() > MAX_JOURNAL_BYTES || bytes.len() < header + JOURNAL_DIGEST_LEN {
            return Err(WalletError::InvalidPendingJournal);
        }
        if bytes[..JOURNAL_MAGIC.len()] != JOURNAL_MAGIC
            || bytes[JOURNAL_MAGIC.len()] != JOURNAL_VERSION
        {
            return Err(WalletError::InvalidPendingJournal);
        }
        let (digest, mut rest) = bytes[header..].split_at(JOURNAL_DIGEST_LEN);
        if digest != Sha256::digest(rest).as_slice() {
            return Err(WalletError::InvalidPendingJournal);
        }
        let journal = <JournalV1 as SchemaRead<'_, DefaultConfig>>::get(&mut rest)
            .map_err(|_| WalletError::InvalidPendingJournal)?;
        if !rest.is_empty() || journal.owner != self.owner.to_bytes() {
            return Err(WalletError::InvalidPendingJournal);
        }
        let mut validated = Vec::with_capacity(journal.entries.len());
        let mut journal_nullifiers = HashSet::new();
        let mut journal_signatures = HashSet::new();
        for record in journal.entries {
            let entry =
                validate_journal_entry(record, &mut journal_nullifiers, &mut journal_signatures)?;
            validated.push(entry);
        }
        if validated.is_empty() {
            return Ok(Vec::new());
        }
        let mut state = self.state();
        let existing_nullifiers = state.reserved_nullifiers();
        if journal_nullifiers
            .iter()
            .any(|nf| existing_nullifiers.contains(nf))
        {
            return Err(WalletError::InvalidPendingJournal);
        }
        let existing_signatures: HashSet<Signature> = state
            .pending
            .values()
            .filter_map(PendingEntry::tracked_signature)
            .collect();
        if journal_signatures
            .iter()
            .any(|sig| existing_signatures.contains(sig))
        {
            return Err(WalletError::InvalidPendingJournal);
        }
        let mut ids = Vec::with_capacity(validated.len());
        for entry in validated {
            state.next_seq += 1;
            let id = PendingId {
                wallet: self.id,
                seq: state.next_seq,
            };
            state.pending.insert(id, entry);
            ids.push(id);
        }
        state.settled_epoch = state.settled_epoch.wrapping_add(1);
        Ok(ids)
    }

    /// Cancel an unsent prepared transaction and release its reserved inputs.
    pub fn cancel(&self, id: PendingId) -> Result<(), WalletError> {
        let mut state = self.state();
        let entry = state
            .pending
            .get(&id)
            .ok_or(WalletError::UnknownPendingTransaction)?;
        if !matches!(entry.state, PendingState::Prepared { .. }) {
            return Err(WalletError::InvalidPendingState(
                "only an unsent prepared transaction can be cancelled",
            ));
        }
        state.pending.remove(&id);
        Ok(())
    }

    /// Assemble a wire-serialized [`VersionedTransaction`] with partial or full
    /// `(signer, signature)` pairs for external or sponsored broadcast.
    pub fn signed_transaction(
        &self,
        id: PendingId,
        signatures: &[(Pubkey, Signature)],
    ) -> Result<Vec<u8>, WalletError> {
        let mut state = self.state();
        let entry = state
            .pending
            .get_mut(&id)
            .ok_or(WalletError::UnknownPendingTransaction)?;
        let PendingState::Prepared { message } = &entry.state else {
            return Err(WalletError::InvalidPendingState(
                "transaction is no longer in Prepared state",
            ));
        };
        let slots = verify_partial_signatures(message, signatures)?;
        let fee_payer_sig = (slots[0] != Signature::default()).then_some(slots[0]);
        let bytes = wincode::serialize(&VersionedTransaction {
            signatures: slots,
            message: message.clone(),
        })
        .map_err(|err| WalletError::Client {
            message: format!("failed to serialize transaction: {err}"),
        })?;
        entry.state = match fee_payer_sig {
            Some(signature) => PendingState::Submitted { signature },
            None => PendingState::External {
                message: message.clone(),
            },
        };
        Ok(bytes)
    }
}

impl From<&Operation> for JournalOperationV1 {
    fn from(operation: &Operation) -> Self {
        match operation {
            Operation::Registration { enable_merging } => Self::Registration {
                enable_merging: *enable_merging,
            },
            Operation::Merging { enabled } => Self::Merging { enabled: *enabled },
            Operation::Deposit {
                depositor,
                deposits,
                created_spl_interfaces,
            } => Self::Deposit {
                depositor: depositor.to_bytes(),
                deposits: deposits
                    .iter()
                    .map(|deposit| JournalDepositV1 {
                        mint: deposit.mint.map(|mint| mint.to_bytes()),
                        amount: deposit.amount,
                    })
                    .collect(),
                created_spl_interfaces: created_spl_interfaces
                    .iter()
                    .map(Pubkey::to_bytes)
                    .collect(),
            },
            Operation::Spend {
                mint,
                payments,
                created_token_accounts,
            } => Self::Spend {
                mint: mint.to_bytes(),
                payments: payments
                    .iter()
                    .map(|payment| match *payment {
                        Payment::Private { recipient, amount } => JournalPaymentV1::Private {
                            recipient: recipient.to_bytes(),
                            amount,
                        },
                        Payment::Shielded { recipient, amount } => JournalPaymentV1::Shielded {
                            recipient: recipient.to_bytes(),
                            amount,
                        },
                        Payment::Public { recipient, amount } => JournalPaymentV1::Public {
                            recipient: recipient.to_bytes(),
                            amount,
                        },
                    })
                    .collect(),
                created_token_accounts: created_token_accounts
                    .iter()
                    .map(Pubkey::to_bytes)
                    .collect(),
            },
            Operation::Merge { mint, amount } => Self::Merge {
                mint: mint.to_bytes(),
                amount: *amount,
            },
        }
    }
}

impl TryFrom<JournalOperationV1> for Operation {
    type Error = WalletError;

    fn try_from(operation: JournalOperationV1) -> Result<Self, Self::Error> {
        Ok(match operation {
            JournalOperationV1::Registration { enable_merging } => {
                Self::Registration { enable_merging }
            }
            JournalOperationV1::Merging { enabled } => Self::Merging { enabled },
            JournalOperationV1::Deposit {
                depositor,
                deposits,
                created_spl_interfaces,
            } => Self::Deposit {
                depositor: Pubkey::new_from_array(depositor),
                deposits: deposits
                    .into_iter()
                    .map(|deposit| DepositAmount {
                        mint: deposit.mint.map(Pubkey::new_from_array),
                        amount: deposit.amount,
                    })
                    .collect(),
                created_spl_interfaces: created_spl_interfaces
                    .into_iter()
                    .map(Pubkey::new_from_array)
                    .collect(),
            },
            JournalOperationV1::Spend {
                mint,
                payments,
                created_token_accounts,
            } => Self::Spend {
                mint: Pubkey::new_from_array(mint),
                payments: payments
                    .into_iter()
                    .map(|payment| {
                        Ok(match payment {
                            JournalPaymentV1::Private { recipient, amount } => Payment::Private {
                                recipient: Pubkey::new_from_array(recipient),
                                amount,
                            },
                            JournalPaymentV1::Shielded { recipient, amount } => Payment::Shielded {
                                recipient: ShieldedAddress::from_bytes(&recipient)
                                    .map_err(|_| WalletError::InvalidPendingJournal)?,
                                amount,
                            },
                            JournalPaymentV1::Public { recipient, amount } => Payment::Public {
                                recipient: Pubkey::new_from_array(recipient),
                                amount,
                            },
                        })
                    })
                    .collect::<Result<Vec<_>, WalletError>>()?,
                created_token_accounts: created_token_accounts
                    .into_iter()
                    .map(Pubkey::new_from_array)
                    .collect(),
            },
            JournalOperationV1::Merge { mint, amount } => Self::Merge {
                mint: Pubkey::new_from_array(mint),
                amount,
            },
        })
    }
}

fn validate_journal_entry(
    record: JournalEntryV1,
    journal_nullifiers: &mut HashSet<[u8; 32]>,
    journal_signatures: &mut HashSet<Signature>,
) -> Result<PendingEntry, WalletError> {
    let operation = Operation::try_from(record.operation)?;
    let needs_indexing = operation.needs_indexing();
    match &operation {
        Operation::Registration { .. } | Operation::Merging { .. } => {
            if !record.reserved_nullifiers.is_empty() {
                return Err(WalletError::InvalidPendingJournal);
            }
        }
        Operation::Deposit { deposits, .. } => {
            let assets: HashSet<Option<Pubkey>> =
                deposits.iter().map(|deposit| deposit.mint).collect();
            if deposits.is_empty()
                || deposits.iter().any(|deposit| deposit.amount == 0)
                || assets.len() != deposits.len()
                || !record.reserved_nullifiers.is_empty()
            {
                return Err(WalletError::InvalidPendingJournal);
            }
        }
        Operation::Spend { payments, .. } => {
            if payments.is_empty()
                || payments.iter().any(|payment| payment.amount() == 0)
                || record.reserved_nullifiers.is_empty()
            {
                return Err(WalletError::InvalidPendingJournal);
            }
        }
        Operation::Merge { amount, .. } => {
            if *amount == 0 || record.reserved_nullifiers.is_empty() {
                return Err(WalletError::InvalidPendingJournal);
            }
        }
    }
    for &nullifier in &record.reserved_nullifiers {
        if !journal_nullifiers.insert(nullifier) {
            return Err(WalletError::InvalidPendingJournal);
        }
    }
    let state = match record.status {
        JournalStatusV1::External { message } => PendingState::External {
            message: decode_v1_message(&message)?,
        },
        JournalStatusV1::Submitted { signature } => {
            let signature = Signature::from(signature);
            if signature == Signature::default() || !journal_signatures.insert(signature) {
                return Err(WalletError::InvalidPendingJournal);
            }
            PendingState::Submitted { signature }
        }
        JournalStatusV1::Confirmed { signature, slot } => {
            let signature = Signature::from(signature);
            if !needs_indexing
                || signature == Signature::default()
                || !journal_signatures.insert(signature)
            {
                return Err(WalletError::InvalidPendingJournal);
            }
            PendingState::Confirmed { signature, slot }
        }
    };
    Ok(PendingEntry {
        operation: Some(operation),
        needs_indexing,
        spends: record.reserved_nullifiers,
        last_valid_block_height: record.last_valid_block_height,
        prepared_slot: record.prepared_slot,
        state,
    })
}

fn decode_v1_message(bytes: &[u8]) -> Result<VersionedMessage, WalletError> {
    let message: VersionedMessage =
        wincode::deserialize(bytes).map_err(|_| WalletError::InvalidPendingJournal)?;
    if !matches!(message, VersionedMessage::V1(_))
        || signer_keys(&message).is_empty()
        || check_v1_size(&message).is_err()
    {
        return Err(WalletError::InvalidPendingJournal);
    }
    Ok(message)
}

pub(crate) fn signer_keys(message: &VersionedMessage) -> &[Pubkey] {
    &message.static_account_keys()[..usize::from(message.header().num_required_signatures)]
}

pub(crate) fn verify_ed25519(signer: &Pubkey, message: &[u8], signature: &Signature) -> bool {
    PublicKey::from_ed25519(&signer.to_bytes()).verify_message(message, signature.as_array())
}

pub(crate) fn verify_all_signatures(
    message: &VersionedMessage,
    signatures: &[Signature],
) -> Result<Vec<Signature>, WalletError> {
    let signers = signer_keys(message);
    if signatures.len() != signers.len() {
        return Err(WalletError::SignatureCountMismatch {
            expected: signers.len(),
            got: signatures.len(),
        });
    }
    let bytes = message.serialize();
    if !signers
        .iter()
        .zip(signatures)
        .all(|(signer, sig)| verify_ed25519(signer, &bytes, sig))
    {
        return Err(WalletError::SignatureInvalid);
    }
    Ok(signatures.to_vec())
}

fn verify_partial_signatures(
    message: &VersionedMessage,
    signatures: &[(Pubkey, Signature)],
) -> Result<Vec<Signature>, WalletError> {
    let signers = signer_keys(message);
    let bytes = message.serialize();
    let mut slots = vec![Signature::default(); signers.len()];
    let mut filled = vec![false; signers.len()];
    for (signer, signature) in signatures {
        let Some(index) = signers.iter().position(|key| key == signer) else {
            return Err(WalletError::SignatureInvalid);
        };
        if filled[index] || !verify_ed25519(signer, &bytes, signature) {
            return Err(WalletError::SignatureInvalid);
        }
        slots[index] = *signature;
        filled[index] = true;
    }
    Ok(slots)
}
