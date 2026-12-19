use std::collections::{BTreeSet, HashMap, HashSet};

use solana_pubkey::Pubkey;
use solana_signature::Signature;
use spr_client::{BlockingIndexer, BlockingRpc, ClientError, IndexerRpcConfig, Rpc};
use spr_event::OutputDataEncoding;
use spr_transaction::{
    is_spend_eligible, max_spendable_amount, serialization::scheme::EncryptedScheme, AssetRegistry,
    History, HistoryEntry, SpendableDecryptionResult, WalletUtxo,
};

use crate::{
    checkpoint::{ExportedCheckpoint, ResumableScan, ScanCheckpoint, ScanOutput},
    error::WalletError,
    prepare::spend_input_caps,
    wallet::Wallet,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balance {
    pub mint: Pubkey,
    pub asset_id: u64,
    pub amount: u64,
    pub reserved: u64,
    pub utxo_count: usize,
}

/// Snapshot of a caught-up wallet scan with zero-network projections for
/// balances, history, spendable UTXOs, and single-spend limits.
#[derive(Clone, Debug)]
pub struct ScanResult {
    pub spendable: SpendableDecryptionResult,
    pub history: History,
    asset_registry: AssetRegistry,
    reserved: HashSet<[u8; 32]>,
    max_spend_inputs: usize,
}

impl ScanResult {
    pub fn balances(&self) -> Vec<Balance> {
        self.spendable
            .balances
            .assets
            .iter()
            .map(|asset| Balance {
                mint: asset.mint,
                asset_id: asset.asset_id,
                amount: asset.amount,
                reserved: asset
                    .utxos
                    .iter()
                    .filter(|utxo| self.reserved.contains(&utxo.nullifier))
                    .map(|utxo| utxo.utxo.amount)
                    .sum(),
                utxo_count: asset.utxos.len(),
            })
            .collect()
    }

    pub fn balance(&self, mint: Pubkey) -> u64 {
        self.spendable
            .balances
            .get_balance(mint)
            .map_or(0, |asset| asset.amount)
    }

    /// Maximum amount a single spend of `mint` with `private_outputs` private
    /// recipient outputs can cover from unreserved UTXOs without merging.
    pub fn max_spendable(&self, mint: Pubkey, private_outputs: usize) -> u64 {
        let (_, cap_exact) = spend_input_caps(self.max_spend_inputs, private_outputs);
        max_spendable_amount(self.spendable.utxos(), mint, &self.reserved, cap_exact)
    }

    pub fn activity(&self) -> Vec<HistoryEntry> {
        self.history.entries()
    }

    pub fn outgoing_recipients(&self, signature: Signature) -> Vec<Pubkey> {
        let history = &self.history;
        let owned: HashSet<_> = history.utxos.iter().map(|utxo| utxo.utxo_hash).collect();
        let mut recipients = BTreeSet::new();
        for tx in history
            .transactions
            .iter()
            .filter(|tx| tx.tx_signature == signature)
        {
            collect_outgoing_recipients(tx, &history.view_tags, &owned, &mut recipients);
        }
        recipients.into_iter().collect()
    }

    /// Confidential recipient addresses for every outgoing transaction in
    /// `history`, computed in a single pass.
    pub fn outgoing_recipients_by_signature(&self) -> HashMap<Signature, Vec<Pubkey>> {
        let history = &self.history;
        let owned: HashSet<_> = history.utxos.iter().map(|utxo| utxo.utxo_hash).collect();
        let mut by_signature: HashMap<Signature, BTreeSet<Pubkey>> = HashMap::new();
        for tx in &history.transactions {
            let mut recipients = BTreeSet::new();
            collect_outgoing_recipients(tx, &history.view_tags, &owned, &mut recipients);
            if !recipients.is_empty() {
                by_signature
                    .entry(tx.tx_signature)
                    .or_default()
                    .extend(recipients);
            }
        }
        by_signature
            .into_iter()
            .map(|(signature, recipients)| (signature, recipients.into_iter().collect()))
            .collect()
    }

    pub fn spendable_utxos(&self) -> Vec<&WalletUtxo> {
        self.spendable
            .utxos()
            .filter(|utxo| is_spend_eligible(utxo) && !self.reserved.contains(&utxo.nullifier))
            .collect()
    }

    pub fn unresolved_asset_ids(&self) -> &BTreeSet<u64> {
        &self.history.unknown_asset_ids
    }

    pub fn unresolved_mints(&self) -> &BTreeSet<Pubkey> {
        &self.history.unknown_mints
    }

    pub fn asset_registry(&self) -> &AssetRegistry {
        &self.asset_registry
    }

    pub fn reserved_nullifiers(&self) -> &HashSet<[u8; 32]> {
        &self.reserved
    }
}

impl<R: BlockingRpc, I: BlockingIndexer> Wallet<R, I> {
    /// The checkpoint the last scan left, or `None` before a scan has left
    /// one: the first scan, or an RPC that reports no finalized slot.
    pub fn export_checkpoint(&self) -> Option<ExportedCheckpoint> {
        // Encoded where it is kept: a copy would take the decryptions cached
        // beside it too, which the bytes leave out.
        let state = self.state();
        let checkpoint = state.scan_checkpoint.as_ref()?;
        Some(ExportedCheckpoint {
            through: checkpoint.through,
            transactions: checkpoint.transaction_count(),
            bytes: checkpoint.export(),
        })
    }

    /// Take a checkpoint an earlier [`Self::export_checkpoint`] gave, so the
    /// next scan resumes from it. `true` when it is the one the wallet now
    /// holds; `false` when the wallet already holds one at least as far
    /// along.
    ///
    /// Bytes that are malformed, of another version, of other keys, or that
    /// changed since they were exported fail with
    /// [`WalletError::InvalidScanCheckpoint`] and change nothing: the next
    /// scan then reads the whole history, which is always right.
    ///
    /// A checkpoint is of one cluster, and does not say which. The
    /// application keeps one per cluster. It is also trusted as the wallet's
    /// own earlier reading: the bytes carry a digest that catches damage,
    /// not a party that rewrites them, so a caller restores only bytes it
    /// stored itself.
    pub fn restore_checkpoint(&self, bytes: &[u8]) -> Result<bool, WalletError> {
        let checkpoint = ScanCheckpoint::import(bytes).ok_or(WalletError::InvalidScanCheckpoint)?;
        if !checkpoint.is_of(&self.keys)? {
            return Err(WalletError::InvalidScanCheckpoint);
        }
        let mut state = self.state();
        let further = state
            .scan_checkpoint
            .as_ref()
            .is_some_and(|kept| kept.through >= checkpoint.through);
        if further {
            return Ok(false);
        }
        state.scan_checkpoint = Some(checkpoint);
        Ok(true)
    }

    /// Scan the indexer caught up to the RPC's confirmed slot.
    pub fn scan(&self) -> Result<ScanResult, WalletError> {
        const MAX_SCAN_RETRIES: usize = 4;
        for _ in 0..MAX_SCAN_RETRIES {
            let (mut reserved, epoch_before) = {
                let state = self.state();
                (state.reserved_nullifiers(), state.settled_epoch)
            };
            let output = self.scan_raw()?;
            let state = self.state();
            if state.settled_epoch != epoch_before {
                continue;
            }
            reserved.extend(state.reserved_nullifiers());
            return Ok(ScanResult {
                spendable: output.spendable,
                history: output.history,
                asset_registry: output.asset_registry,
                reserved,
                max_spend_inputs: self.max_spend_inputs,
            });
        }
        Err(WalletError::Client {
            message: "wallet state changed concurrently during scan; retry".into(),
        })
    }

    pub(crate) fn scan_raw(&self) -> Result<ScanOutput, WalletError> {
        let caught_up = self.caught_up()?;
        let finalized_slot = match self.client.get_finalized_slot() {
            Ok(slot) => Some(slot),
            Err(ClientError::UnsupportedRpcMethod(_)) => None,
            Err(err) => return Err(err.into()),
        };
        let (registry, checkpoint) = {
            let state = self.state();
            (state.assets.registry.clone(), state.scan_checkpoint.clone())
        };
        let mut scan = ResumableScan::new(&self.keys, &registry)
            .with_indexer_config(caught_up)
            .with_asset_discovery();
        if let Some(finalized) = finalized_slot {
            scan = scan.with_finalized_slot(finalized);
        }
        if let Some(checkpoint) = &checkpoint {
            scan = scan.resuming(checkpoint);
        }
        let result = scan.fetch(&self.client);
        let mut state = self.state();
        state.assets.learn(&result);
        if let Ok(scan) = &result {
            if let Some(next) = &scan.checkpoint {
                let advance = state
                    .scan_checkpoint
                    .as_ref()
                    .is_none_or(|prev| next.through >= prev.through);
                if advance {
                    state.scan_checkpoint = Some(next.clone());
                }
            }
        }
        Ok(result?)
    }

    pub(crate) fn caught_up(&self) -> Result<IndexerRpcConfig, WalletError> {
        Ok(IndexerRpcConfig {
            poll: self.client.indexer_config().poll,
            require_slot: Some(self.client.get_slot()?),
        })
    }
}

fn collect_outgoing_recipients(
    tx: &spr_client::ShieldedTransaction,
    view_tags: &BTreeSet<[u8; 32]>,
    owned: &HashSet<[u8; 32]>,
    recipients: &mut BTreeSet<Pubkey>,
) {
    if tx.ring_config.is_some() || tx.ring_program_id.is_some() {
        return;
    }
    for slot in &tx.output_slots {
        if view_tags.contains(&slot.view_tag) || owned.contains(&slot.output_context.hash) {
            continue;
        }
        if matches!(
            slot.output_data(),
            Some(OutputDataEncoding::Encrypted(blob))
                if blob.first() == Some(&EncryptedScheme::Confidential.as_byte())
        ) {
            recipients.insert(Pubkey::new_from_array(slot.view_tag));
        }
    }
}
