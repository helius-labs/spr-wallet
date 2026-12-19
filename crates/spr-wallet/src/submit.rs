use std::{collections::HashSet, thread::sleep, time::Duration};

use solana_commitment_config::CommitmentConfig;
use solana_message::VersionedMessage;
use solana_signature::Signature;
use solana_transaction::versioned::VersionedTransaction;
use solana_transaction_status_client_types::TransactionStatus;
use spr_client::{
    AddressSignature, BlockingIndexer, BlockingRpc, ClientError, HistoryFilters, IndexerPollConfig,
    IndexerRpcConfig, Rpc,
};

use crate::{
    error::{client_message, settles_the_send, WalletError},
    pending::{
        signer_keys, verify_all_signatures, verify_ed25519, PendingId, PendingState,
        ReconcileTarget, SubmittingGuard, TransactionOutcome,
    },
    wallet::Wallet,
};

enum RpcCheck {
    Settled(Result<u64, WalletError>),
    NotConfirmed(String),
}

enum ReconcileStep {
    PollRpc {
        signature: Signature,
        last_valid_block_height: Option<u64>,
    },
    PollIndexer {
        signature: Signature,
        slot: u64,
    },
}

impl<R: BlockingRpc, I: BlockingIndexer> Wallet<R, I> {
    /// Verify `signatures`, broadcast through the configured RPC, and reconcile
    /// the outcome. Invalid signatures leave the entry in `Prepared`.
    pub fn submit(
        &self,
        id: PendingId,
        signatures: &[Signature],
    ) -> Result<TransactionOutcome, WalletError> {
        let (transaction, signature, last_valid_block_height, needs_indexing) = {
            let mut state = self.state();
            let entry = state
                .pending
                .get_mut(&id)
                .ok_or(WalletError::UnknownPendingTransaction)?;
            let PendingState::Prepared { message } = &entry.state else {
                return Err(WalletError::InvalidPendingState(
                    "transaction has already been submitted or exported",
                ));
            };
            let checked = verify_all_signatures(message, signatures)?;
            let signature = checked[0];
            let height = entry.last_valid_block_height;
            let transaction = VersionedTransaction {
                signatures: checked,
                message: message.clone(),
            };
            let needs_indexing = entry.needs_indexing;
            entry.state = PendingState::Submitting { signature };
            (transaction, signature, height, needs_indexing)
        };
        let guard = SubmittingGuard::new(self, id, signature);

        match self.client.process_transaction(transaction) {
            Err(failure) if settles_the_send(&failure) => {
                guard.disarm();
                let err: WalletError = failure.into();
                if err == WalletError::UtxosAlreadySpent {
                    self.state().settle(id);
                } else {
                    self.state().pending.remove(&id);
                }
                Err(err)
            }
            Ok(_) | Err(_) => {
                drop(guard);
                self.reconcile_submitted(
                    Some(id),
                    signature,
                    Some(last_valid_block_height),
                    needs_indexing,
                )
            }
        }
    }

    /// Reconcile a pending transaction, externally broadcast transaction, or
    /// raw signature against RPC history and the indexer. Blockhash expiry
    /// alone never establishes failure or releases reserved inputs.
    pub fn reconcile(
        &self,
        target: impl Into<ReconcileTarget>,
    ) -> Result<TransactionOutcome, WalletError> {
        let (id, step, needs_indexing) = match target.into() {
            ReconcileTarget::Pending(id) => {
                let state = self.state();
                let entry = state
                    .pending
                    .get(&id)
                    .ok_or(WalletError::UnknownPendingTransaction)?;
                let step = match entry.state {
                    PendingState::Submitted { signature } => ReconcileStep::PollRpc {
                        signature,
                        last_valid_block_height: Some(entry.last_valid_block_height),
                    },
                    PendingState::Confirmed { signature, slot } => {
                        ReconcileStep::PollIndexer { signature, slot }
                    }
                    _ => {
                        return Err(WalletError::InvalidPendingState(
                            "transaction is not in Submitted or Confirmed state",
                        ));
                    }
                };
                (Some(id), step, entry.needs_indexing)
            }
            ReconcileTarget::External { id, signature } => {
                let mut state = self.state();
                let entry = state
                    .pending
                    .get_mut(&id)
                    .ok_or(WalletError::UnknownPendingTransaction)?;
                let height = entry.last_valid_block_height;
                let step = match &entry.state {
                    PendingState::Prepared { message } | PendingState::External { message } => {
                        if !verify_ed25519(
                            &signer_keys(message)[0],
                            &message.serialize(),
                            &signature,
                        ) {
                            return Err(WalletError::SignatureInvalid);
                        }
                        entry.state = PendingState::Submitted { signature };
                        ReconcileStep::PollRpc {
                            signature,
                            last_valid_block_height: Some(height),
                        }
                    }
                    PendingState::Submitted {
                        signature: existing,
                    } if *existing == signature => ReconcileStep::PollRpc {
                        signature,
                        last_valid_block_height: Some(height),
                    },
                    PendingState::Confirmed {
                        signature: existing,
                        slot,
                    } if *existing == signature => ReconcileStep::PollIndexer {
                        signature,
                        slot: *slot,
                    },
                    PendingState::Submitted { .. } | PendingState::Confirmed { .. } => {
                        return Err(WalletError::SignatureInvalid);
                    }
                    PendingState::Preparing | PendingState::Submitting { .. } => {
                        return Err(WalletError::InvalidPendingState(
                            "transaction cannot be reconciled externally in its current state",
                        ));
                    }
                };
                (Some(id), step, entry.needs_indexing)
            }
            ReconcileTarget::Signature {
                signature,
                last_valid_block_height,
                needs_indexing,
            } => {
                let state = self.state();
                let matched = state
                    .pending
                    .iter()
                    .find_map(|(&id, entry)| match entry.state {
                        PendingState::Submitted {
                            signature: existing,
                        } if existing == signature => Some((
                            Some(id),
                            ReconcileStep::PollRpc {
                                signature,
                                last_valid_block_height: last_valid_block_height
                                    .or(Some(entry.last_valid_block_height)),
                            },
                            needs_indexing || entry.needs_indexing,
                        )),
                        PendingState::Confirmed {
                            signature: existing,
                            slot,
                        } if existing == signature => Some((
                            Some(id),
                            ReconcileStep::PollIndexer { signature, slot },
                            needs_indexing || entry.needs_indexing,
                        )),
                        _ => None,
                    });
                matched.unwrap_or((
                    None,
                    ReconcileStep::PollRpc {
                        signature,
                        last_valid_block_height,
                    },
                    needs_indexing,
                ))
            }
        };
        match step {
            ReconcileStep::PollRpc {
                signature,
                last_valid_block_height,
            } => self.reconcile_submitted(id, signature, last_valid_block_height, needs_indexing),
            ReconcileStep::PollIndexer { signature, slot } => {
                self.finish_confirmed(id, signature, slot, needs_indexing)
            }
        }
    }

    /// Explicitly recover an expired `External` (abandoned sponsor) or
    /// `Submitted` (`Unknown`) pending transaction.
    ///
    /// - Returns `Ok(None)` when the transaction failed on chain or expired
    ///   without landing or spending reserved inputs (reservations released).
    /// - Returns `Ok(Some(outcome))` when the transaction (or its reserved
    ///   nullifiers) landed on chain (settled if `outcome.is_final()`, still
    ///   held if `PendingIndexing`).
    ///
    /// An `External` transaction has no signature here to ask the RPC about:
    /// its id is the fee payer's signature. Once it has expired it is looked
    /// for by its message among its signer's transactions, so the answer is
    /// read from the chain for every operation, a deposit, a registration or
    /// a merging opt-in included, which reserve nothing a spent nullifier
    /// could tell of. Found, it goes on as a submitted transaction does.
    /// - Returns `Err(_)` without releasing reservations if not yet expired,
    ///   in an invalid state, at `processed` commitment, or if RPC/indexer
    ///   checks fail.
    pub fn abandon(&self, id: PendingId) -> Result<Option<TransactionOutcome>, WalletError> {
        enum Snapshot {
            External {
                message: VersionedMessage,
                last_valid_block_height: u64,
                prepared_slot: u64,
                needs_indexing: bool,
                spends: Vec<[u8; 32]>,
            },
            Submitted {
                signature: Signature,
                last_valid_block_height: u64,
                needs_indexing: bool,
                spends: Vec<[u8; 32]>,
            },
        }

        let snapshot = {
            let state = self.state();
            let entry = state
                .pending
                .get(&id)
                .ok_or(WalletError::UnknownPendingTransaction)?;
            match &entry.state {
                PendingState::External { message } => Snapshot::External {
                    message: message.clone(),
                    last_valid_block_height: entry.last_valid_block_height,
                    prepared_slot: entry.prepared_slot,
                    needs_indexing: entry.needs_indexing,
                    spends: entry.spends.clone(),
                },
                &PendingState::Submitted { signature } => Snapshot::Submitted {
                    signature,
                    last_valid_block_height: entry.last_valid_block_height,
                    needs_indexing: entry.needs_indexing,
                    spends: entry.spends.clone(),
                },
                PendingState::Prepared { .. } => {
                    return Err(WalletError::InvalidPendingState(
                        "use cancel for an unsent prepared transaction",
                    ));
                }
                PendingState::Confirmed { .. } => {
                    return Err(WalletError::InvalidPendingState(
                        "a confirmed transaction cannot be abandoned; reconcile until indexed",
                    ));
                }
                PendingState::Preparing | PendingState::Submitting { .. } => {
                    return Err(WalletError::InvalidPendingState(
                        "transaction cannot be abandoned while in flight",
                    ));
                }
            }
        };

        match snapshot {
            Snapshot::External {
                message,
                last_valid_block_height,
                prepared_slot,
                needs_indexing,
                spends,
            } => {
                let current_block_height = self.client.get_block_height()?;
                if current_block_height <= last_valid_block_height {
                    return Err(WalletError::PendingNotExpired {
                        current_height: current_block_height,
                        last_valid_block_height,
                    });
                }
                // It can no longer land. Whether it did is read from the
                // chain, since the wallet was never told: its id is the fee
                // payer's signature, made after the wallet handed it out.
                if let Some(landed) = self.find_handed_out(&message, prepared_slot)? {
                    let mut state = self.state();
                    let entry = state
                        .pending
                        .get_mut(&id)
                        .ok_or(WalletError::UnknownPendingTransaction)?;
                    if !matches!(entry.state, PendingState::External { .. }) {
                        return Err(WalletError::InvalidPendingState(
                            "transaction state changed concurrently while abandoning",
                        ));
                    }
                    if landed.failed {
                        // Included and failed: it changed nothing.
                        state.settle(id);
                        return Ok(None);
                    }
                    entry.state = PendingState::Submitted {
                        signature: landed.signature,
                    };
                    drop(state);
                    return Ok(Some(self.finish_confirmed(
                        Some(id),
                        landed.signature,
                        landed.slot,
                        needs_indexing,
                    )?));
                }
                if !spends.is_empty() {
                    let caught_up = self.caught_up()?;
                    if let Some((signature, slot)) =
                        self.find_spent_nullifier_on_indexer(&spends, caught_up)?
                    {
                        self.state().settle(id);
                        return Ok(Some(TransactionOutcome::Indexed { signature, slot }));
                    }
                }
                let mut state = self.state();
                match state.pending.get(&id).map(|entry| &entry.state) {
                    Some(PendingState::External { .. }) => {
                        state.settle(id);
                        Ok(None)
                    }
                    None => Err(WalletError::UnknownPendingTransaction),
                    Some(_) => Err(WalletError::InvalidPendingState(
                        "transaction state changed concurrently while abandoning",
                    )),
                }
            }
            Snapshot::Submitted {
                signature,
                last_valid_block_height,
                needs_indexing,
                spends,
            } => {
                if let Some(outcome) = self.abandon_check_rpc(id, signature, needs_indexing)? {
                    return Ok(outcome);
                }
                let current_block_height = self.client.get_block_height()?;
                if current_block_height <= last_valid_block_height {
                    return Err(WalletError::PendingNotExpired {
                        current_height: current_block_height,
                        last_valid_block_height,
                    });
                }
                // Re-check RPC history after observing expiry to close the race
                // where the transaction landed in its final valid block.
                if let Some(outcome) = self.abandon_check_rpc(id, signature, needs_indexing)? {
                    return Ok(outcome);
                }
                if !spends.is_empty() {
                    let caught_up = self.caught_up()?;
                    if let Some((spent_sig, slot)) =
                        self.find_spent_nullifier_on_indexer(&spends, caught_up)?
                    {
                        self.state().settle(id);
                        return Ok(Some(TransactionOutcome::Indexed {
                            signature: spent_sig,
                            slot,
                        }));
                    }
                }
                let mut state = self.state();
                match state.pending.get(&id).map(|entry| &entry.state) {
                    Some(PendingState::Submitted { signature: current })
                        if *current == signature =>
                    {
                        state.settle(id);
                        Ok(None)
                    }
                    None => Err(WalletError::UnknownPendingTransaction),
                    Some(_) => Err(WalletError::InvalidPendingState(
                        "transaction state changed concurrently while abandoning",
                    )),
                }
            }
        }
    }

    /// Looks on chain for a transaction this wallet handed to another fee
    /// payer, by its message: among the transactions of its own signer, from
    /// the slot it was prepared at. `None` when it is not there.
    ///
    /// Called once the transaction can no longer land, so `None` means it
    /// never did. The RPC is held to a slot read here, after that point: a
    /// node that lags behind fails the call, where it would have answered
    /// with a list the transaction is not in yet.
    fn find_handed_out(
        &self,
        message: &VersionedMessage,
        prepared_slot: u64,
    ) -> Result<Option<AddressSignature>, WalletError> {
        const PAGE: usize = 1_000;
        // The fee payer may pay for many accounts' transactions; the signer
        // beside it is this transaction's own.
        let signers = signer_keys(message);
        let address =
            *signers
                .get(1)
                .or(signers.first())
                .ok_or(WalletError::InvalidPendingState(
                    "transaction names no signer",
                ))?;
        let reached = self.client.get_slot()?;

        let mut since_prepared = Vec::new();
        let mut before = None;
        loop {
            let page =
                self.client
                    .get_signatures_for_address(address, before, PAGE, Some(reached))?;
            let Some(oldest) = page.last() else { break };
            let more = page.len() >= PAGE && oldest.slot >= prepared_slot;
            before = Some(oldest.signature);
            since_prepared.extend(
                page.into_iter()
                    .filter(|listed| listed.slot >= prepared_slot),
            );
            if !more {
                break;
            }
        }

        // Oldest first: it landed soon after it was prepared, if at all.
        let wanted = message.serialize();
        for listed in since_prepared.into_iter().rev() {
            let found = self
                .client
                .get_transaction_message(listed.signature)?
                .ok_or_else(|| WalletError::Client {
                    message: format!(
                        "the RPC lists transaction {} and has no transaction under it",
                        listed.signature
                    ),
                })?;
            if found.serialize() == wanted {
                return Ok(Some(listed));
            }
        }
        Ok(None)
    }

    /// `Ok(None)` = not found in RPC history; `Ok(Some(None))` = confirmed
    /// failed on chain (settled); `Ok(Some(Some(outcome)))` = landed on chain.
    fn abandon_check_rpc(
        &self,
        id: PendingId,
        signature: Signature,
        needs_indexing: bool,
    ) -> Result<Option<Option<TransactionOutcome>>, WalletError> {
        let status = self
            .client
            .get_signature_statuses_with_history(vec![signature])?
            .into_iter()
            .next()
            .flatten();
        match status {
            Some(status) if status.satisfies_commitment(CommitmentConfig::confirmed()) => {
                match confirmed_slot(status) {
                    Ok(slot) => {
                        let outcome =
                            self.finish_confirmed(Some(id), signature, slot, needs_indexing)?;
                        Ok(Some(Some(outcome)))
                    }
                    Err(_) => {
                        self.state().settle(id);
                        Ok(Some(None))
                    }
                }
            }
            Some(_) => Err(WalletError::InvalidPendingState(
                "transaction landed at processed commitment; wait for confirmation before abandoning",
            )),
            None => Ok(None),
        }
    }

    fn find_spent_nullifier_on_indexer(
        &self,
        spends: &[[u8; 32]],
        config: IndexerRpcConfig,
    ) -> Result<Option<(Signature, u64)>, WalletError> {
        if spends.is_empty() {
            return Ok(None);
        }
        let spend_set: HashSet<[u8; 32]> = spends.iter().copied().collect();
        for chunk in spends.chunks(1_000) {
            let mut token = None;
            loop {
                let page = self.client.get_shielded_transactions_by_nullifiers(
                    chunk.to_vec(),
                    token,
                    Some(1_000),
                    HistoryFilters::default(),
                    Some(config),
                )?;
                let next = page
                    .continuation(token)
                    .map_err(|_| ClientError::IndexerCursorNotAdvanced)?;
                for item in page.data {
                    for event in item.events {
                        if event.nullifiers.iter().any(|nf| spend_set.contains(nf)) {
                            return Ok(Some((event.tx_signature, event.slot)));
                        }
                    }
                }
                match next {
                    Some(next) => token = Some(next),
                    None => break,
                }
            }
        }
        Ok(None)
    }

    fn reconcile_submitted(
        &self,
        id: Option<PendingId>,
        signature: Signature,
        last_valid_block_height: Option<u64>,
        needs_indexing: bool,
    ) -> Result<TransactionOutcome, WalletError> {
        let poll = self.client.indexer_config().poll;
        let mut last_reason = String::new();
        for delay in attempts(&poll) {
            if !delay.is_zero() {
                sleep(delay);
            }
            match self.check_rpc_history(signature) {
                RpcCheck::Settled(Ok(slot)) => {
                    return self.finish_confirmed(id, signature, slot, needs_indexing);
                }
                RpcCheck::Settled(Err(chain_err)) => {
                    if let Some(id) = id {
                        self.state().settle(id);
                    }
                    return Err(chain_err);
                }
                RpcCheck::NotConfirmed(reason) => last_reason = reason,
            }
            if last_valid_block_height.is_some_and(|height| {
                self.client
                    .get_block_height()
                    .is_ok_and(|current| current > height)
            }) {
                break;
            }
        }
        Ok(TransactionOutcome::Unknown {
            signature,
            reason: last_reason,
        })
    }

    fn finish_confirmed(
        &self,
        id: Option<PendingId>,
        signature: Signature,
        slot: u64,
        needs_indexing: bool,
    ) -> Result<TransactionOutcome, WalletError> {
        if !needs_indexing {
            if let Some(id) = id {
                self.state().settle(id);
            }
            return Ok(TransactionOutcome::Confirmed { signature, slot });
        }
        if let Some(id) = id {
            if let Some(entry) = self.state().pending.get_mut(&id) {
                entry.state = PendingState::Confirmed { signature, slot };
            }
        }
        let poll = self.client.indexer_config().poll;
        for delay in attempts(&poll) {
            if !delay.is_zero() {
                sleep(delay);
            }
            match self.is_indexed_in_slot(signature, slot) {
                Ok(true) => {
                    if let Some(id) = id {
                        self.state().settle(id);
                    }
                    return Ok(TransactionOutcome::Indexed { signature, slot });
                }
                Ok(false) => {}
                Err(failure) if self.client.indexer().should_retry(&failure) => {}
                Err(_) => break,
            }
        }
        Ok(TransactionOutcome::PendingIndexing { signature, slot })
    }

    fn check_rpc_history(&self, signature: Signature) -> RpcCheck {
        let status = self
            .client
            .get_signature_statuses_with_history(vec![signature])
            .map(|statuses| statuses.into_iter().next().flatten());
        match status {
            Ok(Some(status)) if status.satisfies_commitment(CommitmentConfig::confirmed()) => {
                RpcCheck::Settled(confirmed_slot(status))
            }
            Ok(Some(_)) => RpcCheck::NotConfirmed("landed but not confirmed".to_string()),
            Ok(None) => RpcCheck::NotConfirmed("transaction not found in RPC history".to_string()),
            Err(failure) => RpcCheck::NotConfirmed(client_message(&failure)),
        }
    }

    fn is_indexed_in_slot(&self, signature: Signature, slot: u64) -> Result<bool, ClientError> {
        let response = self
            .client
            .get_shielded_transactions_by_signature(signature, None)?;
        Ok(response.transactions.iter().any(|event| {
            let tx = &event.transaction;
            tx.tx_signature == signature && tx.slot == slot && slot <= response.context.slot
        }))
    }
}

fn confirmed_slot(status: TransactionStatus) -> Result<u64, WalletError> {
    match status.err {
        None => Ok(status.slot),
        Some(failure) => Err(ClientError::SolanaRpcTransaction {
            operation: "process_transaction",
            source: failure.into(),
        }
        .into()),
    }
}

fn attempts(poll: &IndexerPollConfig) -> impl Iterator<Item = Duration> + '_ {
    std::iter::once(Duration::ZERO).chain(poll.backoff())
}
