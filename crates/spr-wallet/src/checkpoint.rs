//! Resumable wallet scanning with finalized checkpoints and cached decryptions.

use std::{
    borrow::Cow,
    collections::{BTreeSet, HashSet},
};

use solana_pubkey::Pubkey;
use solana_signature::Signature;
use spr_client::{
    fetch_spl_asset_registrations, ClientError, EncryptedUtxoMatch, HistoryFilters,
    IndexerRpcConfig, Rpc, ShieldedTransaction, SlotFilter,
};
use spr_keypair::X25519Pubkey;
use spr_transaction::{
    verify_owned, AssetRegistry, DecryptionResult, History, OwnedUtxos, ShieldedKeys,
    SpendableDecryptionResult, WalletUtxo,
};

type SeenTxKey = (Signature, Option<u16>, Option<(u16, u64)>);

const PAGE_LIMIT: u32 = 1_000;

/// Output of one resumable scan pass.
#[derive(Clone, Debug)]
pub(crate) struct ScanOutput {
    pub asset_registry: AssetRegistry,
    pub spendable: SpendableDecryptionResult,
    pub history: History,
    pub checkpoint: Option<ScanCheckpoint>,
}

/// Finalized, key-bound wallet history kept between scans so subsequent polls
/// query only slots above `through` and skip re-decrypting finalized history
/// while the asset registry is unchanged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ScanCheckpoint {
    /// Slot `transactions` is complete and final through.
    pub through: u64,
    pub owner_tag: [u8; 32],
    pub nullifier_pubkey: [u8; 32],
    pub viewing_keys: BTreeSet<[u8; 32]>,
    pub transactions: Vec<ShieldedTransaction>,
    /// Hashes of UTXOs already decoded from `transactions`, whose spends at or
    /// below `through` are accounted for.
    pub utxos: BTreeSet<[u8; 32]>,
    /// Asset IDs in finalized `transactions` that an on-chain listing did not
    /// resolve (written only by scans with asset discovery enabled).
    pub unresolved_asset_ids: BTreeSet<u64>,
    /// As `unresolved_asset_ids`, for mints named by deposits and merges.
    pub unresolved_mints: BTreeSet<Pubkey>,
    /// Verified finalized UTXOs, spent nullifiers, and finalized-only unknown
    /// assets, reused while the scan's `AssetRegistry` matches `assets`.
    cached: Option<CachedFinalized>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CachedFinalized {
    assets: AssetRegistry,
    utxos: Vec<WalletUtxo>,
    spent_nullifiers: HashSet<[u8; 32]>,
    unknown_asset_ids: BTreeSet<u64>,
    unknown_mints: BTreeSet<Pubkey>,
}

struct KeyScope {
    owner_tag: [u8; 32],
    nullifier_pubkey: [u8; 32],
    viewing_keys: BTreeSet<[u8; 32]>,
}

impl KeyScope {
    fn from_keys<K: ShieldedKeys + ?Sized>(keys: &K) -> Result<Self, ClientError> {
        let address = keys.address()?;
        let owner_tag = address.signing_pubkey.confidential_view_tag()?;
        let viewing_keys = keys
            .viewing_public_keys()
            .iter()
            .map(X25519Pubkey::u)
            .collect();
        Ok(Self {
            owner_tag,
            nullifier_pubkey: address.nullifier_pubkey,
            viewing_keys,
        })
    }

    fn matches(&self, checkpoint: &ScanCheckpoint) -> bool {
        checkpoint.owner_tag == self.owner_tag
            && checkpoint.nullifier_pubkey == self.nullifier_pubkey
            && checkpoint.viewing_keys == self.viewing_keys
    }
}

/// One incremental scan pass configured with optional checkpoint resumption,
/// indexer freshness requirement, finalized slot, and on-chain asset discovery.
pub(crate) struct ResumableScan<'a, K: ?Sized> {
    keys: &'a K,
    assets: &'a AssetRegistry,
    indexer_config: Option<IndexerRpcConfig>,
    discover_assets: bool,
    resume: Option<&'a ScanCheckpoint>,
    finalized_slot: Option<u64>,
}

impl<'a, K: ShieldedKeys + ?Sized> ResumableScan<'a, K> {
    pub(crate) fn new(keys: &'a K, assets: &'a AssetRegistry) -> Self {
        Self {
            keys,
            assets,
            indexer_config: None,
            discover_assets: false,
            resume: None,
            finalized_slot: None,
        }
    }

    #[must_use]
    pub(crate) fn resuming(mut self, checkpoint: &'a ScanCheckpoint) -> Self {
        self.resume = Some(checkpoint);
        self
    }

    #[must_use]
    pub(crate) fn with_finalized_slot(mut self, slot: u64) -> Self {
        self.finalized_slot = Some(slot);
        self
    }

    #[must_use]
    pub(crate) fn with_indexer_config(mut self, config: IndexerRpcConfig) -> Self {
        self.indexer_config = Some(config);
        self
    }

    #[must_use]
    pub(crate) fn with_asset_discovery(mut self) -> Self {
        self.discover_assets = true;
        self
    }

    pub(crate) fn fetch<I: Rpc + ?Sized>(&self, indexer: &I) -> Result<ScanOutput, ClientError> {
        let key_scope = KeyScope::from_keys(self.keys)?;
        let resume = self.resume.filter(|kept| key_scope.matches(kept));
        let checkpoint_through = self.checkpoint_through(resume);
        let fetched = self.fetch_rounds(indexer, &key_scope, resume, checkpoint_through)?;
        Ok(ScanOutput {
            checkpoint: checkpoint_through
                .map(|through| self.checkpoint(&fetched, &key_scope, through)),
            asset_registry: fetched.asset_registry,
            spendable: fetched.spendable,
            history: History {
                utxos: fetched.owned.utxos,
                transactions: fetched.transactions,
                unknown_asset_ids: fetched.owned.unknown_asset_ids,
                unknown_mints: fetched.owned.unknown_mints,
                view_tags: fetched.tags.into_iter().collect(),
            },
        })
    }

    fn checkpoint_through(&self, resume: Option<&ScanCheckpoint>) -> Option<u64> {
        let required = self.indexer_config.and_then(|config| config.require_slot)?;
        let through = self.finalized_slot?.min(required);
        Some(resume.map_or(through, |kept| kept.through.max(through)))
    }

    fn checkpoint(&self, fetched: &Fetched, key_scope: &KeyScope, through: u64) -> ScanCheckpoint {
        let (unresolved_asset_ids, unresolved_mints) = if self.discover_assets {
            (
                fetched.finalized_unknowns.ids.clone(),
                fetched.finalized_unknowns.mints.clone(),
            )
        } else {
            Default::default()
        };
        let transactions: Vec<ShieldedTransaction> = fetched
            .transactions
            .iter()
            .filter(|tx| tx.slot <= through)
            .cloned()
            .collect();
        let finalized_utxos: Vec<WalletUtxo> = fetched
            .owned
            .utxos
            .iter()
            .filter(|utxo| utxo.slot <= through)
            .cloned()
            .collect();
        let utxos = finalized_utxos.iter().map(|utxo| utxo.utxo_hash).collect();
        let spent_nullifiers = transactions
            .iter()
            .flat_map(|tx| tx.nullifiers.iter().copied())
            .collect();
        let cached = Some(CachedFinalized {
            assets: fetched.asset_registry.clone(),
            utxos: finalized_utxos,
            spent_nullifiers,
            unknown_asset_ids: fetched.finalized_unknowns.ids.clone(),
            unknown_mints: fetched.finalized_unknowns.mints.clone(),
        });
        ScanCheckpoint {
            through,
            owner_tag: key_scope.owner_tag,
            nullifier_pubkey: key_scope.nullifier_pubkey,
            viewing_keys: key_scope.viewing_keys.clone(),
            transactions,
            utxos,
            unresolved_asset_ids,
            unresolved_mints,
            cached,
        }
    }

    fn fetch_rounds<I: Rpc + ?Sized>(
        &self,
        indexer: &I,
        key_scope: &KeyScope,
        resume: Option<&ScanCheckpoint>,
        checkpoint_through: Option<u64>,
    ) -> Result<Fetched, ClientError> {
        let mut assets = self.assets.clone();
        let mut registry_slot: Option<u64> = None;
        let mut tags = vec![key_scope.owner_tag];
        tags.extend(self.keys.viewing_public_keys().iter().map(X25519Pubkey::u));
        let filters = HistoryFilters {
            slot: SlotFilter {
                gt: resume.map(|kept| kept.through),
                ..SlotFilter::default()
            },
        };

        let mut output_tree_id = None;
        let mut seen = HashSet::new();
        let mut transactions = self.unseen(
            &mut seen,
            resume
                .map(|kept| kept.transactions.clone())
                .unwrap_or_default(),
        );
        let mut decrypted = DecryptionResult::default();
        let mut base = resume
            .and_then(|kept| kept.cached.as_ref())
            .filter(|cached| cached.assets == assets)
            .cloned();
        let mut finalized_unknowns =
            base.as_ref()
                .map_or_else(UnknownAssets::default, |cached| UnknownAssets {
                    ids: cached.unknown_asset_ids.clone(),
                    mints: cached.unknown_mints.clone(),
                });
        if base.is_none() && !transactions.is_empty() {
            decrypt_batch(
                self.keys,
                &assets,
                &transactions,
                checkpoint_through,
                &mut decrypted,
                &mut finalized_unknowns,
            )?;
        }
        let mut settled = resume.is_some_and(|kept| {
            let (unknown_ids, unknown_mints) = match &base {
                Some(cached) => (&cached.unknown_asset_ids, &cached.unknown_mints),
                None => (&decrypted.unknown_asset_ids, &decrypted.unknown_mints),
            };
            unknown_ids.is_subset(&kept.unresolved_asset_ids)
                && unknown_mints.is_subset(&kept.unresolved_mints)
        });
        let mut batch = self.unseen(
            &mut seen,
            tagged_transactions(
                indexer,
                &tags,
                filters,
                self.indexer_config,
                &mut output_tree_id,
            )?,
        );
        let mut queried = HashSet::new();
        loop {
            let (newer, older): (Vec<_>, Vec<_>) = batch
                .drain(..)
                .partition(|tx| registry_slot.is_none_or(|covered| tx.slot > covered));
            decrypt_batch(
                self.keys,
                &assets,
                &older,
                checkpoint_through,
                &mut decrypted,
                &mut finalized_unknowns,
            )?;
            let (earlier_ids, earlier_mints) = if registry_slot.is_some() || settled {
                (
                    std::mem::take(&mut decrypted.unknown_asset_ids),
                    std::mem::take(&mut decrypted.unknown_mints),
                )
            } else {
                Default::default()
            };
            decrypt_batch(
                self.keys,
                &assets,
                &newer,
                checkpoint_through,
                &mut decrypted,
                &mut finalized_unknowns,
            )?;
            let unsettled_base_unknowns = registry_slot.is_none()
                && !settled
                && base.as_ref().is_some_and(|cached| {
                    !(cached.unknown_asset_ids.is_empty() && cached.unknown_mints.is_empty())
                });
            let needs_refresh =
                self.discover_assets && (has_unknown_assets(&decrypted) || unsettled_base_unknowns);
            decrypted.unknown_asset_ids.extend(earlier_ids);
            decrypted.unknown_mints.extend(earlier_mints);
            transactions.extend(older);
            transactions.extend(newer);
            if needs_refresh {
                let min_context_slot = transactions
                    .iter()
                    .map(|tx| tx.slot)
                    .chain(self.indexer_config.and_then(|config| config.require_slot))
                    .max();
                let mut inserted = false;
                for mint in fetch_spl_asset_registrations(indexer, min_context_slot)? {
                    match assets.asset_id(&mint.asset) {
                        Ok(asset_id) if asset_id == mint.asset_id => continue,
                        Ok(_) => {
                            return Err(ClientError::InvalidSplAssetRegistry { mint: mint.asset })
                        }
                        Err(_) => {
                            assets.insert(mint.asset_id, mint.asset)?;
                            inserted = true;
                        }
                    }
                }
                registry_slot = min_context_slot.or(Some(0));
                settled = false;
                if inserted {
                    base = None;
                    decrypted = DecryptionResult::default();
                    finalized_unknowns = UnknownAssets::default();
                    decrypt_batch(
                        self.keys,
                        &assets,
                        &transactions,
                        checkpoint_through,
                        &mut decrypted,
                        &mut finalized_unknowns,
                    )?;
                }
            }
            let delta = verify_owned(self.keys, &decrypted)?;
            let owned = combine_owned(base.as_ref(), delta, &decrypted.spent_nullifiers);
            let spendable = owned.spendable();
            let (accounted, unaccounted): (Vec<_>, Vec<_>) = spendable
                .utxos()
                .filter(|utxo| queried.insert(utxo.nullifier))
                .partition(|utxo| {
                    resume.is_none_or(|kept| {
                        utxo.slot > kept.through || kept.utxos.contains(&utxo.utxo_hash)
                    })
                });
            let nullifiers = |utxos: Vec<&WalletUtxo>| -> Vec<_> {
                utxos.into_iter().map(|utxo| utxo.nullifier).collect()
            };
            let mut spends = spending_transactions(
                indexer,
                &nullifiers(accounted),
                filters,
                self.indexer_config,
                &mut output_tree_id,
            )?;
            if let (false, Some(kept)) = (unaccounted.is_empty(), resume) {
                // Bound the lookup with `slot.gte` so Photon validates history
                // coverage back to the earliest creation slot, and require at
                // least `kept.through` so a lagging indexer cannot miss a spend.
                let historical_filters = HistoryFilters {
                    slot: SlotFilter {
                        gte: unaccounted.iter().map(|utxo| utxo.slot).min(),
                        ..SlotFilter::default()
                    },
                };
                spends.extend(spending_transactions(
                    indexer,
                    &nullifiers(unaccounted),
                    historical_filters,
                    Some(required_through(self.indexer_config, kept.through)),
                    &mut output_tree_id,
                )?);
            }
            batch = self.unseen(&mut seen, spends);
            if batch.is_empty() {
                return Ok(Fetched {
                    asset_registry: assets,
                    tags,
                    transactions,
                    owned,
                    finalized_unknowns,
                    spendable: spendable
                        .with_latest_tree_id(output_tree_id)
                        .with_transaction_keys(self.keys)?,
                });
            }
        }
    }

    fn unseen(
        &self,
        seen: &mut HashSet<SeenTxKey>,
        transactions: Vec<ShieldedTransaction>,
    ) -> Vec<ShieldedTransaction> {
        transactions
            .into_iter()
            .filter(|tx| {
                let leaf = tx
                    .proofless
                    .then(|| tx.output_slots.first())
                    .flatten()
                    .map(|slot| (slot.output_context.tree_id, slot.output_context.leaf_index));
                seen.insert((tx.tx_signature, tx.event_index, leaf))
            })
            .collect()
    }
}

fn required_through(config: Option<IndexerRpcConfig>, slot: u64) -> IndexerRpcConfig {
    let config = config.unwrap_or_default();
    IndexerRpcConfig {
        require_slot: Some(
            config
                .require_slot
                .map_or(slot, |required| required.max(slot)),
        ),
        ..config
    }
}

fn has_unknown_assets(decrypted: &DecryptionResult) -> bool {
    !(decrypted.unknown_asset_ids.is_empty() && decrypted.unknown_mints.is_empty())
}

#[derive(Default)]
struct UnknownAssets {
    ids: BTreeSet<u64>,
    mints: BTreeSet<Pubkey>,
}

/// Decrypts `batch` into `decrypted`, recording unknown assets from finalized
/// transactions (`tx.slot <= through`) separately so unfinalized activity
/// neither invalidates the cache nor leaks phantom unknowns into checkpoints.
fn decrypt_batch<K: ShieldedKeys + ?Sized>(
    keys: &K,
    assets: &AssetRegistry,
    batch: &[ShieldedTransaction],
    through: Option<u64>,
    decrypted: &mut DecryptionResult,
    finalized_unknowns: &mut UnknownAssets,
) -> Result<(), ClientError> {
    if batch.is_empty() {
        return Ok(());
    }
    let Some(through) = through else {
        decrypted.extend(keys, batch, assets)?;
        return Ok(());
    };
    if batch.iter().all(|tx| tx.slot > through) {
        decrypted.extend(keys, batch, assets)?;
        return Ok(());
    }
    let (finalized, unfinalized) = if batch.iter().all(|tx| tx.slot <= through) {
        (Cow::Borrowed(batch), Vec::new())
    } else {
        let (fin, unfin): (Vec<_>, Vec<_>) =
            batch.iter().cloned().partition(|tx| tx.slot <= through);
        (Cow::Owned(fin), unfin)
    };
    let prev_ids = std::mem::take(&mut decrypted.unknown_asset_ids);
    let prev_mints = std::mem::take(&mut decrypted.unknown_mints);
    let result = decrypted.extend(keys, &finalized, assets);
    if result.is_ok() {
        finalized_unknowns.ids.extend(&decrypted.unknown_asset_ids);
        finalized_unknowns.mints.extend(&decrypted.unknown_mints);
    }
    decrypted.unknown_asset_ids.extend(prev_ids);
    decrypted.unknown_mints.extend(prev_mints);
    result?;
    if !unfinalized.is_empty() {
        decrypted.extend(keys, &unfinalized, assets)?;
    }
    Ok(())
}

fn combine_owned(
    base: Option<&CachedFinalized>,
    delta: OwnedUtxos,
    delta_spent: &HashSet<[u8; 32]>,
) -> OwnedUtxos {
    let Some(base) = base else {
        return delta;
    };
    let mut utxos = base.utxos.clone();
    if !delta.utxos.is_empty() {
        utxos.extend(delta.utxos);
        utxos.sort_by_key(|utxo| {
            (
                utxo.slot,
                *utxo.tx_signature.as_array(),
                utxo.tree_id(),
                utxo.leaf_index,
                utxo.slot_index,
            )
        });
        let mut claimed = HashSet::with_capacity(utxos.len());
        utxos.retain(|utxo| claimed.insert(utxo.utxo_hash));
    }
    let spent = utxos
        .iter()
        .map(|utxo| utxo.nullifier)
        .filter(|nullifier| {
            base.spent_nullifiers.contains(nullifier) || delta_spent.contains(nullifier)
        })
        .collect();
    let mut unknown_asset_ids = base.unknown_asset_ids.clone();
    unknown_asset_ids.extend(delta.unknown_asset_ids);
    let mut unknown_mints = base.unknown_mints.clone();
    unknown_mints.extend(delta.unknown_mints);
    OwnedUtxos {
        utxos,
        spent,
        unknown_asset_ids,
        unknown_mints,
    }
}

struct Fetched {
    asset_registry: AssetRegistry,
    tags: Vec<[u8; 32]>,
    transactions: Vec<ShieldedTransaction>,
    owned: OwnedUtxos,
    finalized_unknowns: UnknownAssets,
    spendable: SpendableDecryptionResult,
}

fn tagged_transactions<I: Rpc + ?Sized>(
    indexer: &I,
    tags: &[[u8; 32]],
    filters: HistoryFilters,
    config: Option<IndexerRpcConfig>,
    output_tree_id: &mut Option<u16>,
) -> Result<Vec<ShieldedTransaction>, ClientError> {
    let mut transactions = Vec::new();
    let mut token = None;
    loop {
        let page = indexer.get_shielded_transactions_by_tags(
            tags.to_vec(),
            token,
            Some(PAGE_LIMIT),
            filters,
            config,
        )?;
        let next = page
            .continuation(token)
            .map_err(|_| ClientError::IndexerCursorNotAdvanced)?;
        *output_tree_id = page.output_tree_id;
        transactions.extend(
            page.data
                .into_iter()
                .flat_map(|item| item.events)
                .filter(|tx| !tx.proofless),
        );
        match next {
            Some(next) => token = Some(next),
            None => break,
        }
    }
    let mut token = None;
    loop {
        let page = indexer.get_encrypted_utxos_by_tags(
            tags.to_vec(),
            token,
            Some(PAGE_LIMIT),
            filters,
            config,
        )?;
        let next = page
            .continuation(token)
            .map_err(|_| ClientError::IndexerCursorNotAdvanced)?;
        *output_tree_id = page.output_tree_id;
        transactions.extend(
            page.data
                .into_iter()
                .flat_map(|item| item.outputs)
                .filter_map(EncryptedUtxoMatch::into_proofless_transaction),
        );
        match next {
            Some(next) => token = Some(next),
            None => break,
        }
    }
    Ok(transactions)
}

fn spending_transactions<I: Rpc + ?Sized>(
    indexer: &I,
    nullifiers: &[[u8; 32]],
    filters: HistoryFilters,
    config: Option<IndexerRpcConfig>,
    output_tree_id: &mut Option<u16>,
) -> Result<Vec<ShieldedTransaction>, ClientError> {
    let mut transactions = Vec::new();
    for chunk in nullifiers.chunks(PAGE_LIMIT as usize) {
        let mut token = None;
        loop {
            let page = indexer.get_shielded_transactions_by_nullifiers(
                chunk.to_vec(),
                token,
                Some(PAGE_LIMIT),
                filters,
                config,
            )?;
            let next = page
                .continuation(token)
                .map_err(|_| ClientError::IndexerCursorNotAdvanced)?;
            *output_tree_id = page.output_tree_id;
            transactions.extend(page.data.into_iter().flat_map(|item| item.events));
            match next {
                Some(next) => token = Some(next),
                None => break,
            }
        }
    }
    Ok(transactions)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use solana_account::Account;
    use spr_client::{
        rpc::{
            GetEncryptedUtxosByTagsResponse, GetShieldedTransactionsByNullifiersResponse,
            GetShieldedTransactionsByTagsResponse, PaginationToken, ProgramAccountsFilter,
            TransactionEvents, TransactionOutputs,
        },
        Context, OutputContext, OutputSlot,
    };
    use spr_interface::{pda, state::SplAssetRegistry, PROGRAM_ID_PUBKEY};
    use spr_keypair::{ShieldedKeypair, SigningKey, ViewingKey};
    use spr_transaction::{
        serialization::{
            confidential::{Confidential, ConfidentialEncode},
            proofless::{Proofless, ProoflessEncode},
        },
        Data, DecryptRequest, DeriveRequest, LocalShieldedKeys, Mint, OwnerCx, TransactionError,
        TransactionKeyRequest, Utxo, UtxoSerialization,
    };

    use super::*;

    const TREE: u16 = 2;
    const MINT_A: Pubkey = Pubkey::new_from_array([11; 32]);
    const MINT_B: Pubkey = Pubkey::new_from_array([22; 32]);
    const CONTEXT: Context = Context {
        block_time: 0,
        slot: 0,
    };

    #[derive(Default)]
    struct TestIndexer {
        first_slot: Option<u64>,
        persisted: Option<u64>,
        registrations: Vec<(Pubkey, Account)>,
        registry_reads: RefCell<usize>,
        tagged: Vec<ShieldedTransaction>,
        deposits: Vec<EncryptedUtxoMatch>,
        spends: Vec<ShieldedTransaction>,
        floors: RefCell<Vec<Option<u64>>>,
        slot_filters: RefCell<Vec<SlotFilter>>,
        required_slots: RefCell<Vec<Option<u64>>>,
    }

    impl TestIndexer {
        fn check_read(
            &self,
            token: Option<PaginationToken>,
            filters: HistoryFilters,
            config: Option<IndexerRpcConfig>,
        ) -> Result<(), ClientError> {
            let required = config.and_then(|c| c.require_slot);
            self.required_slots.borrow_mut().push(required);
            self.floors.borrow_mut().push(filters.slot.gt);
            self.slot_filters.borrow_mut().push(filters.slot);
            if let (Some(indexed), Some(required)) = (self.persisted, required) {
                if required > indexed {
                    return Err(ClientError::IndexerNotCaughtUp {
                        required,
                        indexed,
                        attempts: 1,
                    });
                }
            }
            let needed = token
                .map(|t| t.slot())
                .max(filters.slot.floor().map(|s| s.saturating_add(1)));
            if needed
                .zip(self.first_slot)
                .is_some_and(|(start, first)| start < first)
            {
                return Err(ClientError::Indexer(
                    "the requested history precedes the indexed history".into(),
                ));
            }
            Ok(())
        }
    }

    impl Rpc for TestIndexer {
        fn get_program_accounts_filtered(
            &self,
            _program_id: Pubkey,
            _filter: &ProgramAccountsFilter,
        ) -> Result<Vec<(Pubkey, Account)>, ClientError> {
            *self.registry_reads.borrow_mut() += 1;
            Ok(self.registrations.clone())
        }

        fn get_shielded_transactions_by_tags(
            &self,
            tags: Vec<[u8; 32]>,
            token: Option<PaginationToken>,
            _limit: Option<u32>,
            filters: HistoryFilters,
            config: Option<IndexerRpcConfig>,
        ) -> Result<GetShieldedTransactionsByTagsResponse, ClientError> {
            self.check_read(token, filters, config)?;
            let matching: Vec<_> = self
                .tagged
                .iter()
                .filter(|tx| filters.slot.contains(tx.slot))
                .filter(|tx| tx.output_slots.iter().any(|s| tags.contains(&s.view_tag)))
                .cloned()
                .collect();
            Ok(GetShieldedTransactionsByTagsResponse {
                context: CONTEXT,
                output_tree_id: Some(TREE),
                data: TransactionEvents::group(matching, |tx| (tx.slot, tx.tx_signature)),
                pagination_token: None,
            })
        }

        fn get_encrypted_utxos_by_tags(
            &self,
            tags: Vec<[u8; 32]>,
            token: Option<PaginationToken>,
            _limit: Option<u32>,
            filters: HistoryFilters,
            config: Option<IndexerRpcConfig>,
        ) -> Result<GetEncryptedUtxosByTagsResponse, ClientError> {
            self.check_read(token, filters, config)?;
            let matching: Vec<_> = self
                .deposits
                .iter()
                .filter(|dep| filters.slot.contains(dep.slot))
                .filter(|dep| tags.contains(&dep.output_slot.view_tag))
                .cloned()
                .collect();
            Ok(GetEncryptedUtxosByTagsResponse {
                context: CONTEXT,
                output_tree_id: Some(TREE),
                data: TransactionOutputs::group(matching, |dep| (dep.slot, dep.tx_signature)),
                pagination_token: None,
            })
        }

        fn get_shielded_transactions_by_nullifiers(
            &self,
            nullifiers: Vec<[u8; 32]>,
            token: Option<PaginationToken>,
            _limit: Option<u32>,
            filters: HistoryFilters,
            config: Option<IndexerRpcConfig>,
        ) -> Result<GetShieldedTransactionsByNullifiersResponse, ClientError> {
            self.check_read(token, filters, config)?;
            let matching: Vec<_> = self
                .spends
                .iter()
                .filter(|tx| filters.slot.contains(tx.slot))
                .filter(|tx| tx.nullifiers.iter().any(|n| nullifiers.contains(n)))
                .cloned()
                .collect();
            Ok(GetShieldedTransactionsByNullifiersResponse {
                context: CONTEXT,
                output_tree_id: Some(TREE),
                data: TransactionEvents::group(matching, |tx| (tx.slot, tx.tx_signature)),
                pagination_token: None,
            })
        }
    }

    struct CountingKeys<K> {
        inner: K,
        decrypts: RefCell<usize>,
        derives: RefCell<usize>,
    }

    impl<K> CountingKeys<K> {
        fn new(inner: K) -> Self {
            Self {
                inner,
                decrypts: RefCell::new(0),
                derives: RefCell::new(0),
            }
        }

        fn take_counts(&self) -> (usize, usize) {
            (self.decrypts.replace(0), self.derives.replace(0))
        }
    }

    impl<K: ShieldedKeys> ShieldedKeys for CountingKeys<K> {
        fn address(&self) -> Result<spr_keypair::shielded::ShieldedAddress, TransactionError> {
            self.inner.address()
        }

        fn viewing_public_keys(&self) -> Vec<X25519Pubkey> {
            self.inner.viewing_public_keys()
        }

        fn decrypt(
            &self,
            requests: &[DecryptRequest<'_>],
        ) -> Result<Vec<Vec<u8>>, TransactionError> {
            *self.decrypts.borrow_mut() += requests.len();
            self.inner.decrypt(requests)
        }

        fn derive(&self, requests: &[DeriveRequest]) -> Result<Vec<[u8; 32]>, TransactionError> {
            *self.derives.borrow_mut() += requests.len();
            self.inner.derive(requests)
        }

        fn transaction_keys(
            &self,
            requests: &[TransactionKeyRequest],
        ) -> Result<Vec<ViewingKey>, TransactionError> {
            self.inner.transaction_keys(requests)
        }
    }

    struct Note {
        hash: [u8; 32],
        nullifier: [u8; 32],
    }

    fn keypair(seed: u8) -> ShieldedKeypair {
        ShieldedKeypair::from_keypair(SigningKey::from_ed25519_bytes(&[seed; 32])).unwrap()
    }

    fn note_of(owner: &ShieldedKeypair, utxo: &Utxo) -> Note {
        let nullifier_pubkey = owner.nullifier_key.pubkey().unwrap();
        let hash = utxo
            .hash(&nullifier_pubkey, &[0; 32], &[0; 32], TREE)
            .unwrap();
        Note {
            nullifier: owner.nullifier(&hash, &utxo.blinding).unwrap(),
            hash,
        }
    }

    fn confidential(owner: &ShieldedKeypair, asset: Mint, slot: u8) -> (ShieldedTransaction, Note) {
        let utxo = Utxo {
            owner: owner.signing_key.pubkey(),
            asset,
            amount: 100 + u64::from(slot),
            blinding: [
                0, slot, 3, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 1,
            ],
            ring_program_id: None,
            data: Data::default(),
        };
        let note = note_of(owner, &utxo);
        let tx_key = ViewingKey::from_bytes(&[slot.wrapping_add(11); 32]);
        let salt = [slot.wrapping_add(3); 16];
        let assets =
            AssetRegistry::new((asset != Mint::SOL).then_some((asset.asset_id, asset.asset)))
                .unwrap();
        let cx = OwnerCx {
            owner: utxo.owner,
            assets: &assets,
            ring_program_id: None,
            first_nullifier: None,
        };
        let view_tag = owner.signing_key.pubkey().confidential_view_tag().unwrap();
        let encode = ConfidentialEncode {
            tx: tx_key.clone(),
            recipient_pubkey: owner.viewing_key.pubkey(),
            salt,
            slot_index: 0,
        };
        let payload = Confidential::encode(&[utxo], &cx, view_tag, &encode)
            .unwrap()
            .data;
        let tx = ShieldedTransaction {
            tx_signature: Signature::from([slot; 64]),
            slot: u64::from(slot),
            event_index: Some(0),
            tx_viewing_pk: Some(tx_key.pubkey()),
            salt: Some(salt),
            proofless: false,
            ring_config: None,
            ring_program_id: None,
            nullifiers: Vec::new(),
            output_slots: vec![OutputSlot {
                view_tag,
                output_context: OutputContext {
                    hash: note.hash,
                    tree_id: TREE,
                    leaf_index: u64::from(slot),
                },
                payload,
            }],
            messages: Vec::new(),
        };
        (tx, note)
    }

    fn deposit(
        owner: &ShieldedKeypair,
        asset: Mint,
        amount: u64,
        slot: u8,
    ) -> (EncryptedUtxoMatch, Note) {
        let utxo = Utxo {
            owner: owner.signing_key.pubkey(),
            asset,
            amount,
            blinding: [
                0, slot, 9, 4, 5, 6, 7, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 2,
            ],
            ring_program_id: None,
            data: Data::default(),
        };
        let note = note_of(owner, &utxo);
        let assets =
            AssetRegistry::new((asset != Mint::SOL).then_some((asset.asset_id, asset.asset)))
                .unwrap();
        let cx = OwnerCx {
            owner: utxo.owner,
            assets: &assets,
            ring_program_id: None,
            first_nullifier: None,
        };
        let view_tag = owner.viewing_key.pubkey().u();
        let encode = ProoflessEncode {
            owner_hash: owner.shielded_address().unwrap().owner_hash().unwrap(),
            data_hash: None,
            ring_data_hash: None,
        };
        let payload = Proofless::encode(&[utxo], &cx, view_tag, &encode)
            .unwrap()
            .data;
        let dep = EncryptedUtxoMatch {
            tx_signature: Signature::from([slot.wrapping_add(100); 64]),
            slot: u64::from(slot),
            tx_viewing_pk: None,
            salt: None,
            output_slot: OutputSlot {
                view_tag,
                output_context: OutputContext {
                    hash: note.hash,
                    tree_id: TREE,
                    leaf_index: u64::from(slot),
                },
                payload,
            },
        };
        (dep, note)
    }

    fn spend(note: &Note, slot: u8) -> ShieldedTransaction {
        ShieldedTransaction {
            tx_signature: Signature::from([slot.wrapping_add(200); 64]),
            slot: u64::from(slot),
            event_index: Some(0),
            tx_viewing_pk: None,
            salt: None,
            proofless: false,
            ring_config: None,
            ring_program_id: None,
            nullifiers: vec![note.nullifier],
            output_slots: Vec::new(),
            messages: Vec::new(),
        }
    }

    fn registry_account(mint: Mint) -> (Pubkey, Account) {
        let mut data = vec![spr_interface::state::discriminator::SPL_ASSET_REGISTRY];
        data.extend_from_slice(&[0; 7]);
        data.extend_from_slice(&mint.asset.to_bytes());
        data.extend_from_slice(&mint.asset_id.to_le_bytes());
        assert_eq!(data.len(), SplAssetRegistry::SIZE);
        (
            pda::spl_asset_registry(&mint.asset),
            Account {
                lamports: 1,
                data,
                owner: PROGRAM_ID_PUBKEY,
                executable: false,
                rent_epoch: 0,
            },
        )
    }

    fn scan_at<'a, K: ShieldedKeys + ?Sized>(
        keys: &'a K,
        assets: &'a AssetRegistry,
        require_slot: u64,
        finalized_slot: u64,
    ) -> ResumableScan<'a, K> {
        ResumableScan::new(keys, assets)
            .with_indexer_config(IndexerRpcConfig::at_slot(require_slot))
            .with_finalized_slot(finalized_slot)
    }

    #[test]
    fn historical_spend_lookup_requires_history_back_to_earliest_creation_slot() {
        let owner = keypair(7);
        let token = Mint::new(MINT_B, 3);
        let (dep_early, early) = deposit(&owner, token, 41, 2);
        let (dep_late, late) = deposit(&owner, token, 19, 6);
        let full = TestIndexer {
            deposits: vec![dep_early, dep_late],
            spends: vec![spend(&early, 2), spend(&late, 8)],
            persisted: Some(50),
            ..Default::default()
        };
        let kept = scan_at(&owner, &AssetRegistry::default(), 20, 10)
            .fetch(&full)
            .unwrap()
            .checkpoint
            .unwrap();
        let assets = AssetRegistry::new([(3, token.asset)]).unwrap();

        // Replica retaining slots 9..=50 fails Photon's coverage check for `slot.gte = 2`.
        let truncated = TestIndexer {
            first_slot: Some(9),
            persisted: Some(50),
            ..Default::default()
        };
        let err = scan_at(&owner, &assets, 30, 25)
            .resuming(&kept)
            .fetch(&truncated);
        assert!(matches!(err, Err(ClientError::Indexer(_))));
        assert_eq!(
            truncated.slot_filters.borrow().last().copied(),
            Some(SlotFilter {
                gte: Some(2),
                ..Default::default()
            })
        );

        // Replica lagging behind `kept.through` is also rejected.
        let lagging = TestIndexer {
            persisted: Some(5),
            ..Default::default()
        };
        let err = scan_at(&owner, &assets, 5, 25)
            .resuming(&kept)
            .fetch(&lagging);
        assert!(matches!(
            err,
            Err(ClientError::IndexerNotCaughtUp {
                required: 10,
                indexed: 5,
                ..
            })
        ));

        // Complete indexer finds both the same-slot spend (2) and later spend (8).
        let retry = scan_at(&owner, &assets, 30, 25)
            .resuming(&kept)
            .fetch(&full)
            .unwrap();
        assert_eq!(retry.spendable.utxos().count(), 0);
    }

    #[test]
    fn correcting_wrong_asset_mapping_recovers_finalized_payment_and_recaches() {
        let owner = keypair(7);
        let counting = CountingKeys::new(keypair(7));
        let token = Mint::new(MINT_B, 3);
        let (payment, expected) = confidential(&owner, token, 1);
        let indexer = TestIndexer {
            tagged: vec![payment],
            ..Default::default()
        };
        let stale = AssetRegistry::new([(3, MINT_A)]).unwrap();
        let corrected = AssetRegistry::new([(3, MINT_B)]).unwrap();

        let first = scan_at(&counting, &stale, 20, 10).fetch(&indexer).unwrap();
        assert_eq!(first.spendable.utxos().count(), 0);
        assert!(first.history.unknown_asset_ids.is_empty());
        let kept = first.checkpoint.unwrap();

        let resumed = scan_at(&counting, &corrected, 30, 25)
            .resuming(&kept)
            .fetch(&indexer)
            .unwrap();
        assert_eq!(
            resumed
                .spendable
                .utxos()
                .map(|u| u.utxo_hash)
                .collect::<Vec<_>>(),
            vec![expected.hash]
        );

        counting.take_counts();
        let kept = resumed.checkpoint.unwrap();
        let steady = scan_at(&counting, &corrected, 40, 35)
            .resuming(&kept)
            .fetch(&indexer)
            .unwrap();
        assert_eq!(steady.spendable.utxos().count(), 1);
        assert_eq!(counting.take_counts(), (0, 0));
    }

    #[test]
    fn unresolved_finalized_asset_keeps_cache_during_recent_activity_and_reorg() {
        let owner = keypair(7);
        let keys = CountingKeys::new(keypair(7));
        let mut tagged: Vec<_> = (1..=100u8)
            .map(|slot| confidential(&owner, Mint::SOL, slot).0)
            .collect();
        tagged.push(confidential(&owner, Mint::new(MINT_B, 3), 101).0);
        let (mut unfinalized_unknown, _) = confidential(&owner, Mint::new(MINT_A, 99), 116);
        unfinalized_unknown.output_slots[0].output_context.hash = [0; 32];
        tagged.push(unfinalized_unknown);
        let mut indexer = TestIndexer {
            tagged,
            deposits: vec![deposit(&owner, Mint::SOL, 1, 115).0],
            ..Default::default()
        };
        let assets = AssetRegistry::default();

        let first = scan_at(&keys, &assets, 120, 110).fetch(&indexer).unwrap();
        assert_eq!(first.history.unknown_asset_ids, BTreeSet::from([3, 99]));
        let kept = first.checkpoint.unwrap();
        assert_eq!(kept.transactions.len(), 101);

        // Drop unfinalized unknown tx while keeping unfinalized deposit:
        // zero re-decryptions, finalized unknown 3 kept, phantom 99 gone.
        indexer.tagged.pop();
        keys.take_counts();
        let resumed = scan_at(&keys, &assets, 121, 111)
            .resuming(&kept)
            .fetch(&indexer)
            .unwrap();
        assert_eq!(keys.take_counts().0, 0);
        assert_eq!(resumed.spendable.utxos().count(), 101);
        assert_eq!(resumed.history.unknown_asset_ids, BTreeSet::from([3]));
    }

    #[test]
    fn checkpoint_invalidates_on_key_scope_change_and_keeps_reordered_viewing_keys() {
        let retired_vk = ViewingKey::from_bytes(&[70; 32]);
        let active_vk = ViewingKey::from_bytes(&[71; 32]);
        let retired_owner = ShieldedKeypair::with_viewing_key(
            SigningKey::from_ed25519_bytes(&[7; 32]),
            retired_vk.clone(),
        )
        .unwrap();
        let active_owner = ShieldedKeypair::with_viewing_key(
            SigningKey::from_ed25519_bytes(&[7; 32]),
            active_vk.clone(),
        )
        .unwrap();
        let (dep, dep_note) = deposit(&retired_owner, Mint::SOL, 50, 2);
        let (tx, tx_note) = confidential(&retired_owner, Mint::SOL, 3);
        let indexer = TestIndexer {
            deposits: vec![dep],
            tagged: vec![tx],
            ..Default::default()
        };
        let assets = AssetRegistry::default();

        let active_only = LocalShieldedKeys::from_keypair(&active_owner).unwrap();
        let with_retired = LocalShieldedKeys::new(
            active_owner.shielded_address().unwrap(),
            vec![active_vk.clone(), retired_vk.clone()],
            active_owner.nullifier_key.clone(),
        )
        .unwrap();
        let reordered = LocalShieldedKeys::new(
            retired_owner.shielded_address().unwrap(),
            vec![retired_vk, active_vk],
            retired_owner.nullifier_key.clone(),
        )
        .unwrap();

        let kept = scan_at(&active_only, &assets, 20, 10)
            .fetch(&indexer)
            .unwrap()
            .checkpoint
            .unwrap();
        indexer.floors.take();

        // Restoring retired viewing key discards the checkpoint and scans in full.
        let restored = scan_at(&with_retired, &assets, 20, 5)
            .resuming(&kept)
            .fetch(&indexer)
            .unwrap();
        assert!(indexer.floors.take().iter().all(Option::is_none));
        assert_eq!(
            restored
                .spendable
                .utxos()
                .map(|u| u.utxo_hash)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([dep_note.hash, tx_note.hash])
        );
        let restored_kept = restored.checkpoint.unwrap();
        assert_eq!(restored_kept.through, 5);

        // Reordering the same viewing keys still hits the checkpoint.
        let reordered_scan = scan_at(&reordered, &assets, 30, 25)
            .resuming(&restored_kept)
            .fetch(&indexer)
            .unwrap();
        assert!(indexer.floors.take().iter().all(|f| *f == Some(5)));
        assert_eq!(reordered_scan.spendable.utxos().count(), 2);
    }

    #[test]
    fn settled_unresolved_assets_skip_relisting_until_new_transaction_arrives() {
        let owner = keypair(7);
        let (mut bogus, _) = confidential(&owner, Mint::new(MINT_A, 9), 2);
        bogus.output_slots[0].output_context.hash = [0; 32];
        let mut indexer = TestIndexer {
            tagged: vec![bogus],
            ..Default::default()
        };
        let assets = AssetRegistry::default();

        // Discovery settles bogus id 9 for the finalized transaction.
        let first = scan_at(&owner, &assets, 20, 10)
            .with_asset_discovery()
            .fetch(&indexer)
            .unwrap();
        assert_eq!(*indexer.registry_reads.borrow(), 1);
        let kept = first.checkpoint.unwrap();

        // Resuming with no new txs skips registry listing.
        let second = scan_at(&owner, &first.asset_registry, 30, 20)
            .with_asset_discovery()
            .resuming(&kept)
            .fetch(&indexer)
            .unwrap();
        assert_eq!(*indexer.registry_reads.borrow(), 1);
        let kept = second.checkpoint.unwrap();

        // A later mint registered under id 9 + a new payment triggers discovery.
        let registered = Mint::new(MINT_B, 9);
        indexer.registrations.push(registry_account(registered));
        let (payment, paid) = confidential(&owner, registered, 25);
        indexer.tagged.push(payment);
        let third = scan_at(&owner, &second.asset_registry, 35, 30)
            .with_asset_discovery()
            .resuming(&kept)
            .fetch(&indexer)
            .unwrap();
        assert_eq!(*indexer.registry_reads.borrow(), 2);
        assert_eq!(
            third
                .spendable
                .utxos()
                .map(|u| u.utxo_hash)
                .collect::<Vec<_>>(),
            vec![paid.hash]
        );
    }
}
