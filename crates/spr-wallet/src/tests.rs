use std::{
    collections::{HashMap, VecDeque},
    panic::{catch_unwind, AssertUnwindSafe},
    sync::{Arc, Barrier, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

use http::{HeaderMap, StatusCode};
use serde_json::json;
use solana_account::Account;
use solana_hash::Hash;
use solana_instruction::{error::InstructionError, AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_message::VersionedMessage;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;
use solana_transaction_error::TransactionError as ChainError;
use solana_transaction_status_client_types::{TransactionConfirmationStatus, TransactionStatus};
use spr_api::{ApiError, BlockingHttpClient, HttpRequest, HttpResponse};
use spr_client::{
    compile_message,
    prover::known_proving_keys,
    rpc::{
        Context, EncryptedUtxoMatch, GetEncryptedUtxosByTagsResponse, GetMerkleProofsResponse,
        GetNonInclusionProofsResponse, GetShieldedTransactionsByNullifiersResponse,
        GetShieldedTransactionsBySignatureResponse, GetShieldedTransactionsByTagsResponse,
        GetUserRecordsResponse, HistoryFilters, IndexedShieldedTransaction, MerkleContext,
        MerkleProof, NonInclusionProof, PaginationToken, TransactionEvents, TransactionOutputs,
    },
    AddressSignature, ClientError, ComputeBudgetConfig, IndexerPollConfig, IndexerRpcConfig,
    ProofDataSource, ProverClient, Rpc, SprClient, UnsignedMessage, WitnessReader,
};
use spr_interface::{
    error::ShieldedPoolError,
    pda,
    state::{discriminator, ProtocolConfig, SplAssetRegistry},
    PROGRAM_ID_PUBKEY, SPL_TOKEN_PROGRAM_ID,
};
use spr_keypair::{NullifierKey, PublicKey, ShieldedAddress, ViewingKey};
use spr_transaction::{
    instructions::transact::MAX_SPEND_INPUTS,
    serialization::proofless::{Proofless, ProoflessEncode},
    AssetRegistry, Data, LocalShieldedKeys, Mint, OutputContext, OutputSlot, OwnerCx,
    ShieldedTransaction, Utxo, UtxoSerialization, SOL_MINT,
};
use spr_user_registry_interface::{
    user_record_pda, user_registry_program_id, MergeEncryptionScheme, UserRecord,
};

use crate::{
    derivation_message,
    error::redact_api_keys,
    pending::{PendingState, PreparingGuard},
    prepare::{check_v1_size, merge_expiry},
    DepositAmount, Operation, Payment, PendingStatus, PreparedTransaction, ReconcileTarget,
    RegistrationStatus, TransactionOutcome, Wallet, WalletError,
};

const SLOT: u64 = 10;
const TREE: u16 = 2;
const LAST_VALID_BLOCK_HEIGHT: u64 = 100;

type ProverHook = Arc<dyn Fn(&HttpRequest) -> Result<HttpResponse, ApiError> + Send + Sync>;

#[derive(Default)]
struct MockState {
    pause_read: Option<(Arc<Barrier>, Arc<Barrier>)>,
    slot: u64,
    finalized_slot: Option<u64>,
    output_tree_id: Option<u16>,
    scan_floors: Vec<Option<u64>>,
    block_height: u64,
    accounts: HashMap<Pubkey, Account>,
    program_accounts: HashMap<Pubkey, Vec<(Pubkey, Account)>>,
    program_accounts_calls: usize,
    encrypted_utxos: Vec<TransactionOutputs<EncryptedUtxoMatch, Signature>>,
    leaf_indices: HashMap<[u8; 32], u64>,
    nullifier_txs: Vec<TransactionEvents<ShieldedTransaction, Signature>>,
    indexed_by_sig: HashMap<Signature, GetShieldedTransactionsBySignatureResponse>,
    user_records: HashMap<Pubkey, Option<UserRecord>>,
    send_results: VecDeque<SendBehavior>,
    sent_transactions: Vec<VersionedTransaction>,
    history_statuses: HashMap<Signature, VecDeque<Result<Option<TransactionStatus>, String>>>,
    /// The transactions that name an address, newest first.
    address_history: HashMap<Pubkey, Vec<AddressSignature>>,
    transaction_messages: HashMap<Signature, VersionedMessage>,
    /// The slot the node that lists an address's transactions has reached,
    /// when it lags behind `slot`.
    history_node_slot: Option<u64>,
    /// The slot each listing was required to have reached.
    history_required: Vec<Option<u64>>,
    /// Every transaction whose message was asked for.
    message_reads: Vec<Signature>,
    prover_hook: Option<ProverHook>,
}

enum SendBehavior {
    Ok(TransactionStatus),
    Err(ClientError),
    Panic,
}

#[derive(Clone)]
struct MockBackend(Arc<Mutex<MockState>>);

impl std::fmt::Debug for MockBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MockBackend")
    }
}

impl MockBackend {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(MockState {
            slot: SLOT,
            output_tree_id: Some(TREE),
            block_height: 1,
            ..Default::default()
        })))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, MockState> {
        self.0.lock().unwrap()
    }
}

impl WitnessReader for MockBackend {}

impl BlockingHttpClient for MockBackend {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse, ApiError> {
        let hook = self.state().prover_hook.clone();
        match hook {
            Some(hook) => hook(&request),
            None => Ok(invalid_proof_response(&request)),
        }
    }
}

impl Rpc for MockBackend {
    fn get_account(&self, address: Pubkey) -> Result<Option<Account>, ClientError> {
        Ok(self.state().accounts.get(&address).cloned())
    }

    fn get_multiple_accounts(
        &self,
        addresses: Vec<Pubkey>,
    ) -> Result<Vec<Option<Account>>, ClientError> {
        let state = self.state();
        Ok(addresses
            .into_iter()
            .map(|addr| state.accounts.get(&addr).cloned())
            .collect())
    }

    fn get_program_accounts(
        &self,
        program_id: Pubkey,
    ) -> Result<Vec<(Pubkey, Account)>, ClientError> {
        let mut state = self.state();
        state.program_accounts_calls += 1;
        Ok(state
            .program_accounts
            .get(&program_id)
            .cloned()
            .unwrap_or_default())
    }

    fn get_program_accounts_filtered(
        &self,
        program_id: Pubkey,
        _filter: &spr_client::rpc::ProgramAccountsFilter,
    ) -> Result<Vec<(Pubkey, Account)>, ClientError> {
        self.get_program_accounts(program_id)
    }

    fn get_latest_blockhash(&self) -> Result<(Hash, u64), ClientError> {
        Ok((Hash::new_from_array([7; 32]), LAST_VALID_BLOCK_HEIGHT))
    }

    fn get_block_height(&self) -> Result<u64, ClientError> {
        Ok(self.state().block_height)
    }

    fn get_slot(&self) -> Result<u64, ClientError> {
        Ok(self.state().slot)
    }

    fn get_finalized_slot(&self) -> Result<u64, ClientError> {
        self.state()
            .finalized_slot
            .ok_or(ClientError::UnsupportedRpcMethod("get_finalized_slot"))
    }

    fn process_transaction(
        &self,
        transaction: VersionedTransaction,
    ) -> Result<Signature, ClientError> {
        let sig = transaction.signatures[0];
        let behavior = {
            let mut state = self.state();
            state.sent_transactions.push(transaction);
            let behavior = state
                .send_results
                .pop_front()
                .unwrap_or_else(|| SendBehavior::Ok(confirmed_status(state.slot, None)));
            if let SendBehavior::Ok(ref status) = behavior {
                state
                    .history_statuses
                    .entry(sig)
                    .or_default()
                    .push_back(Ok(Some(status.clone())));
            }
            behavior
        };
        match behavior {
            SendBehavior::Ok(_) => Ok(sig),
            SendBehavior::Err(err) => Err(err),
            SendBehavior::Panic => panic!("simulated panic during RPC broadcast"),
        }
    }

    fn get_signature_statuses_with_history(
        &self,
        signatures: Vec<Signature>,
    ) -> Result<Vec<Option<TransactionStatus>>, ClientError> {
        let mut state = self.state();
        let mut out = Vec::with_capacity(signatures.len());
        for sig in signatures {
            if let Some(queue) = state.history_statuses.get_mut(&sig) {
                let item = match queue.len() {
                    0 => Ok(None),
                    1 => queue.front().unwrap().clone(),
                    _ => queue.pop_front().unwrap(),
                };
                out.push(item.map_err(ClientError::Rpc)?);
            } else {
                out.push(None);
            }
        }
        Ok(out)
    }

    fn get_signatures_for_address(
        &self,
        address: Pubkey,
        before: Option<Signature>,
        limit: usize,
        min_context_slot: Option<u64>,
    ) -> Result<Vec<AddressSignature>, ClientError> {
        let mut state = self.state();
        state.history_required.push(min_context_slot);
        let reached = state.history_node_slot.unwrap_or(state.slot);
        if min_context_slot.is_some_and(|required| required > reached) {
            return Err(ClientError::Rpc(
                "Minimum context slot has not been reached".into(),
            ));
        }
        let listed = state
            .address_history
            .get(&address)
            .cloned()
            .unwrap_or_default();
        let from = match before {
            Some(before) => listed
                .iter()
                .position(|entry| entry.signature == before)
                .map_or(listed.len(), |at| at + 1),
            None => 0,
        };
        Ok(listed[from..].iter().take(limit).copied().collect())
    }

    fn get_transaction_message(
        &self,
        signature: Signature,
    ) -> Result<Option<VersionedMessage>, ClientError> {
        let mut state = self.state();
        state.message_reads.push(signature);
        Ok(state.transaction_messages.get(&signature).cloned())
    }

    fn get_encrypted_utxos_by_tags(
        &self,
        _tags: Vec<[u8; 32]>,
        _pagination_token: Option<PaginationToken>,
        _limit: Option<u32>,
        filters: HistoryFilters,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetEncryptedUtxosByTagsResponse, ClientError> {
        let mut state = self.state();
        state.scan_floors.push(filters.slot.gt);
        let data = state
            .encrypted_utxos
            .iter()
            .filter_map(|item| {
                let outputs: Vec<_> = item
                    .outputs
                    .iter()
                    .filter(|out| filters.slot.contains(out.slot))
                    .cloned()
                    .collect();
                (!outputs.is_empty()).then_some(TransactionOutputs {
                    signature: item.signature,
                    slot: item.slot,
                    outputs,
                })
            })
            .collect();
        Ok(GetEncryptedUtxosByTagsResponse {
            context: Context {
                block_time: 0,
                slot: state.slot,
            },
            output_tree_id: state.output_tree_id,
            data,
            pagination_token: None,
        })
    }

    fn get_shielded_transactions_by_tags(
        &self,
        _tags: Vec<[u8; 32]>,
        _pagination_token: Option<PaginationToken>,
        _limit: Option<u32>,
        filters: HistoryFilters,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetShieldedTransactionsByTagsResponse, ClientError> {
        let mut state = self.state();
        state.scan_floors.push(filters.slot.gt);
        Ok(GetShieldedTransactionsByTagsResponse {
            context: Context {
                block_time: 0,
                slot: state.slot,
            },
            output_tree_id: state.output_tree_id,
            data: Vec::new(),
            pagination_token: None,
        })
    }

    fn get_shielded_transactions_by_nullifiers(
        &self,
        _nullifiers: Vec<[u8; 32]>,
        _pagination_token: Option<PaginationToken>,
        _limit: Option<u32>,
        filters: HistoryFilters,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetShieldedTransactionsByNullifiersResponse, ClientError> {
        let mut state = self.state();
        state.scan_floors.push(filters.slot.gt);
        let data = state
            .nullifier_txs
            .iter()
            .filter_map(|item| {
                let events: Vec<_> = item
                    .events
                    .iter()
                    .filter(|ev| filters.slot.contains(ev.slot))
                    .cloned()
                    .collect();
                (!events.is_empty()).then_some(TransactionEvents {
                    signature: item.signature,
                    slot: item.slot,
                    events,
                })
            })
            .collect();
        let reply = GetShieldedTransactionsByNullifiersResponse {
            context: Context {
                block_time: 0,
                slot: state.slot,
            },
            output_tree_id: state.output_tree_id,
            data,
            pagination_token: None,
        };
        let pause = state.pause_read.take();
        drop(state);
        if let Some((entered, resume)) = pause {
            entered.wait();
            resume.wait();
        }
        Ok(reply)
    }

    fn get_shielded_transactions_by_signature(
        &self,
        signature: Signature,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetShieldedTransactionsBySignatureResponse, ClientError> {
        let state = self.state();
        Ok(state
            .indexed_by_sig
            .get(&signature)
            .cloned()
            .unwrap_or_else(|| GetShieldedTransactionsBySignatureResponse {
                context: Context {
                    block_time: 0,
                    slot: state.slot,
                },
                output_tree_id: Some(TREE),
                transactions: Vec::new(),
            }))
    }

    fn get_user_records(
        &self,
        owners: Vec<Pubkey>,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetUserRecordsResponse, ClientError> {
        let state = self.state();
        let records = owners
            .into_iter()
            .map(|owner| state.user_records.get(&owner).cloned().flatten())
            .collect();
        Ok(GetUserRecordsResponse {
            context: Context {
                block_time: 0,
                slot: state.slot,
            },
            records,
        })
    }

    fn get_merkle_proofs(
        &self,
        tree_account: Pubkey,
        leaves: Vec<[u8; 32]>,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetMerkleProofsResponse, ClientError> {
        let state = self.state();
        let proofs = leaves
            .into_iter()
            .enumerate()
            .map(|(i, leaf)| MerkleProof {
                leaf,
                merkle_context: MerkleContext {
                    tree_type: 1,
                    tree: tree_account,
                },
                path: vec![[0; 32]; 32],
                leaf_index: state.leaf_indices.get(&leaf).copied().unwrap_or(i as u64),
                root: [1; 32],
                root_seq: 1,
                root_index: 0,
            })
            .collect();
        Ok(GetMerkleProofsResponse {
            context: Context {
                block_time: 0,
                slot: state.slot,
            },
            proofs,
        })
    }

    fn get_non_inclusion_proofs(
        &self,
        tree_account: Pubkey,
        leaves: Vec<[u8; 32]>,
        _config: Option<IndexerRpcConfig>,
    ) -> Result<GetNonInclusionProofsResponse, ClientError> {
        let state = self.state();
        let proofs = leaves
            .into_iter()
            .map(|leaf| NonInclusionProof {
                leaf,
                merkle_context: MerkleContext {
                    tree_type: 2,
                    tree: tree_account,
                },
                path: vec![[0; 32]; 40],
                low_element: [0; 32],
                low_element_index: 0,
                high_element: [0; 32],
                high_element_index: 0,
                root: [2; 32],
                root_seq: 1,
                root_index: 0,
            })
            .collect();
        Ok(GetNonInclusionProofsResponse {
            context: Context {
                block_time: 0,
                slot: state.slot,
            },
            proofs,
        })
    }
}

type TestWallet = Wallet<MockBackend, MockBackend>;

fn fast_poll() -> IndexerPollConfig {
    IndexerPollConfig {
        num_retries: 2,
        delay_ms: 1,
        max_delay_ms: 1,
    }
}

fn test_client(backend: &MockBackend) -> SprClient<MockBackend, MockBackend> {
    let prover = ProverClient::with_client("http://127.0.0.1:1".into(), backend.clone());
    SprClient::new(backend.clone(), backend.clone(), prover)
        .with_proof_data_source(ProofDataSource::Client)
}

fn open_wallet(signer: &Keypair, backend: &MockBackend) -> TestWallet {
    let client = test_client(backend).with_indexer_poll_config(fast_poll());
    let owner = signer.pubkey();
    let sig = signer.sign_message(&derivation_message(&owner));
    Wallet::from_derivation_signature(owner, sig.as_ref(), client).unwrap()
}

fn invalid_proof_response(request: &HttpRequest) -> HttpResponse {
    // Valid BN254 generator points (compress cleanly), bogus Groth16 pairing.
    let stem = request
        .url
        .split('?')
        .next()
        .unwrap_or(&request.url)
        .rsplit('/')
        .next()
        .expect("prove URL");
    let name = format!("{stem}.key");
    let sha256 = known_proving_keys()
        .find(|(known, _)| *known == name)
        .map(|(_, sha256)| hex::encode(sha256))
        .expect("known proving key");
    let body = json!({
        "proof": {
            "ar": ["0x1", "0x2"],
            "bs": [["0x0", "0x0"], ["0x0", "0x0"]],
            "krs": ["0x1", "0x2"],
            "provingKeySha256": sha256,
        }
    })
    .to_string()
    .into_bytes();
    HttpResponse {
        status: StatusCode::OK,
        headers: HeaderMap::new(),
        body,
    }
}

fn confirmed_status(slot: u64, err: Option<ChainError>) -> TransactionStatus {
    TransactionStatus {
        slot,
        confirmations: None,
        status: match &err {
            None => Ok(()),
            Some(e) => Err(e.clone()),
        },
        err,
        confirmation_status: Some(TransactionConfirmationStatus::Confirmed),
    }
}

fn processed_status(slot: u64) -> TransactionStatus {
    TransactionStatus {
        slot,
        confirmations: Some(0),
        status: Ok(()),
        err: None,
        confirmation_status: Some(TransactionConfirmationStatus::Processed),
    }
}

fn indexed_response(
    context_slot: u64,
    tx_slot: u64,
    signature: Signature,
) -> GetShieldedTransactionsBySignatureResponse {
    GetShieldedTransactionsBySignatureResponse {
        context: Context {
            block_time: 0,
            slot: context_slot,
        },
        output_tree_id: Some(TREE),
        transactions: vec![IndexedShieldedTransaction {
            event_index: 0,
            transaction: ShieldedTransaction {
                slot: tx_slot,
                tx_signature: signature,
                event_index: Some(0),
                tx_viewing_pk: None,
                salt: None,
                output_slots: Vec::new(),
                messages: Vec::new(),
                nullifiers: Vec::new(),
                proofless: true,
                ring_config: None,
                ring_program_id: None,
            },
        }],
    }
}

fn make_user_record_account(
    owner: Pubkey,
    address: &ShieldedAddress,
    merging_enabled: bool,
) -> (Account, UserRecord) {
    let (_, bump) = user_record_pda(&owner);
    let record = UserRecord {
        owner,
        bump,
        nullifier_pubkey: address.nullifier_pubkey,
        viewing_pubkey: *address.viewing_pubkey.as_bytes(),
        merge_encryption: if merging_enabled {
            MergeEncryptionScheme::PoseidonCtrV1
        } else {
            MergeEncryptionScheme::Disabled
        },
    };
    let mut data = vec![UserRecord::DISCRIMINATOR];
    data.extend_from_slice(&owner.to_bytes());
    data.push(bump);
    data.extend_from_slice(&record.nullifier_pubkey);
    data.extend_from_slice(&record.viewing_pubkey);
    data.push(u8::from(merging_enabled));
    assert_eq!(data.len(), UserRecord::SIZE);
    let account = Account {
        lamports: 1_000_000,
        data,
        owner: user_registry_program_id(),
        executable: false,
        rent_epoch: 0,
    };
    (account, record)
}

fn register_user(
    backend: &MockBackend,
    owner: Pubkey,
    address: &ShieldedAddress,
    merging_enabled: bool,
    indexed_matches: bool,
) {
    let (account, record) = make_user_record_account(owner, address, merging_enabled);
    let (pda, _) = user_record_pda(&owner);
    let mut state = backend.state();
    state.accounts.insert(pda, account);
    let indexed = if indexed_matches {
        Some(record)
    } else {
        Some(UserRecord {
            nullifier_pubkey: [0x55; 32],
            ..record
        })
    };
    state.user_records.insert(owner, indexed);
}

fn register_spl_mint(backend: &MockBackend, mint: Pubkey, asset_id: u64, registered: bool) {
    let mut state = backend.state();
    state.accounts.insert(
        mint,
        Account {
            lamports: 1_000_000,
            data: vec![0; 82],
            owner: Pubkey::new_from_array(SPL_TOKEN_PROGRAM_ID),
            executable: false,
            rent_epoch: 0,
        },
    );
    if registered {
        let mut data = vec![discriminator::SPL_ASSET_REGISTRY];
        data.extend_from_slice(&[0; 7]);
        data.extend_from_slice(&mint.to_bytes());
        data.extend_from_slice(&asset_id.to_le_bytes());
        assert_eq!(data.len(), SplAssetRegistry::SIZE);
        let pda = pda::spl_asset_registry(&mint);
        let account = Account {
            lamports: 1_000_000,
            data,
            owner: PROGRAM_ID_PUBKEY,
            executable: false,
            rent_epoch: 0,
        };
        state.accounts.insert(pda, account.clone());
        state
            .program_accounts
            .entry(PROGRAM_ID_PUBKEY)
            .or_default()
            .push((pda, account));
    }
}

fn set_protocol_config(backend: &MockBackend, authority: Pubkey, permissionless_spl: bool) {
    let config = ProtocolConfig {
        discriminator: discriminator::PROTOCOL_CONFIG,
        protocol_authority: authority,
        tree_creation_authority: authority,
        forester_authority: authority,
        ring_creation_authority: authority,
        fee_authority: authority,
        tree_creation_is_permissionless: 0,
        ring_activation_is_permissionless: 0,
        spl_interface_creation_is_permissionless: u8::from(permissionless_spl),
        next_tree_id: 1,
    };
    let bytes = bytemuck_bytes(&config);
    backend.state().accounts.insert(
        pda::protocol_config(),
        Account {
            lamports: 1_000_000,
            data: bytes,
            owner: PROGRAM_ID_PUBKEY,
            executable: false,
            rent_epoch: 0,
        },
    );
}

/// A deposit of one asset, SOL when `mint` is `None`.
fn deposit_of(mint: Option<Pubkey>, amount: u64) -> Vec<DepositAmount> {
    vec![DepositAmount::new(mint, amount)]
}

fn bytemuck_bytes<T>(value: &T) -> Vec<u8> {
    // SAFETY: ProtocolConfig is #[repr(C)] plain old data with no padding holes read beyond size.
    let ptr = (value as *const T).cast::<u8>();
    unsafe { std::slice::from_raw_parts(ptr, std::mem::size_of::<T>()) }.to_vec()
}

fn add_deposit_utxo(
    backend: &MockBackend,
    wallet: &TestWallet,
    asset: Mint,
    amount: u64,
    seed: u8,
    slot: u64,
) -> [u8; 32] {
    add_deposit_on_tree(backend, wallet, asset, amount, seed, slot, TREE)
}

fn add_deposit_on_tree(
    backend: &MockBackend,
    wallet: &TestWallet,
    asset: Mint,
    amount: u64,
    seed: u8,
    slot: u64,
    tree_id: u16,
) -> [u8; 32] {
    let address = wallet.shielded_address();
    let registered = (asset != Mint::SOL).then_some((asset.asset_id, asset.asset));
    let assets = AssetRegistry::new(registered).unwrap();
    let mut blinding = [0u8; 32];
    blinding[31] = seed.max(1);
    let utxo = Utxo {
        owner: address.signing_pubkey,
        asset,
        amount,
        blinding,
        ring_program_id: None,
        data: Data::default(),
    };
    let hash = utxo
        .hash(&address.nullifier_pubkey, &[0; 32], &[0; 32], tree_id)
        .unwrap();
    let nullifier = wallet
        .keys
        .nullifier_key()
        .nullifier(&hash, &blinding)
        .unwrap();
    let message = Proofless::encode(
        std::slice::from_ref(&utxo),
        &OwnerCx {
            owner: address.signing_pubkey,
            assets: &assets,
            ring_program_id: None,
            first_nullifier: None,
        },
        [0; 32],
        &ProoflessEncode {
            owner_hash: address.owner_hash().unwrap(),
            data_hash: None,
            ring_data_hash: None,
        },
    )
    .unwrap();
    let sig = Signature::from([seed.wrapping_add(10); 64]);
    let mut state = backend.state();
    state.leaf_indices.insert(hash, seed as u64);
    state.encrypted_utxos.push(TransactionOutputs {
        slot,
        signature: sig,
        outputs: vec![EncryptedUtxoMatch {
            slot,
            tx_signature: sig,
            output_slot: OutputSlot {
                view_tag: address.viewing_pubkey.u(),
                output_context: OutputContext {
                    hash,
                    tree_id,
                    leaf_index: seed as u64,
                },
                payload: message.data,
            },
            tx_viewing_pk: None,
            salt: None,
        }],
    });
    nullifier
}

fn prepare_reserved_tx(
    wallet: &TestWallet,
    payer: Pubkey,
    extra_signer: Option<Pubkey>,
    spends: Vec<[u8; 32]>,
    operation: Operation,
    last_valid_block_height: u64,
) -> PreparedTransaction {
    let mut accounts = vec![AccountMeta::new(payer, true)];
    if let Some(other) = extra_signer {
        if other != payer {
            accounts.push(AccountMeta::new(other, true));
        }
    }
    let ix = Instruction {
        program_id: Pubkey::new_unique(),
        accounts,
        data: vec![1, 2, 3],
    };
    let unsigned = UnsignedMessage::compile(
        &payer,
        vec![ix],
        (Hash::new_from_array([9; 32]), last_valid_block_height),
        ComputeBudgetConfig::for_instruction_count(1),
    )
    .unwrap();
    let mut state = wallet.state();
    let id = state.begin_preparing(wallet.id, spends);
    state.finish_preparing(id, operation, unsigned, SLOT)
}

/// Puts a transaction on chain as the fee payer sent it: under `signature`,
/// newest in the history of `address`.
fn land(
    backend: &MockBackend,
    address: Pubkey,
    signature: Signature,
    slot: u64,
    message: &VersionedMessage,
    failed: bool,
) {
    let mut state = backend.state();
    state.address_history.entry(address).or_default().insert(
        0,
        AddressSignature {
            signature,
            slot,
            failed,
        },
    );
    state
        .transaction_messages
        .insert(signature, message.clone());
}

fn solana_rpc_tx_error(chain_err: ChainError) -> ClientError {
    ClientError::SolanaRpcTransaction {
        operation: "process_transaction",
        source: chain_err.into(),
    }
}

#[test]
fn keys_derive_export_import_and_reject_mismatches() {
    let signer = Keypair::new();
    let other = Keypair::new();
    let backend = MockBackend::new();
    let msg = derivation_message(&signer.pubkey());
    assert_eq!(msg, derivation_message(&signer.pubkey()));

    let wallet = open_wallet(&signer, &backend);
    assert_eq!(wallet.owner(), signer.pubkey());

    // Wrong length, wrong message, and wrong signer are rejected.
    let client = || test_client(&backend);
    assert_eq!(
        Wallet::from_derivation_signature(signer.pubkey(), &[1, 2, 3], client()).err(),
        Some(WalletError::InvalidDerivationSignature)
    );
    let wrong_msg_sig = signer.sign_message(b"other");
    assert_eq!(
        Wallet::from_derivation_signature(signer.pubkey(), wrong_msg_sig.as_ref(), client()).err(),
        Some(WalletError::InvalidDerivationSignature)
    );
    let wrong_signer_sig = other.sign_message(&msg);
    assert_eq!(
        Wallet::from_derivation_signature(signer.pubkey(), wrong_signer_sig.as_ref(), client())
            .err(),
        Some(WalletError::InvalidDerivationSignature)
    );

    // Export -> import roundtrip and Debug redaction.
    let exported = wallet.export_keys();
    let debug = format!("{exported:?}");
    assert!(debug.contains("<redacted>"));
    let reopened = Wallet::from_keys(signer.pubkey(), exported.clone(), client()).unwrap();
    assert_eq!(reopened.shielded_address(), wallet.shielded_address());

    // Tampered public key fails import.
    let mut bad_keys = exported.clone();
    bad_keys.nullifier_public_key[0] ^= 0xff;
    assert_eq!(
        Wallet::from_keys(signer.pubkey(), bad_keys, client()).err(),
        Some(WalletError::InvalidWalletKeys)
    );

    // Keys belonging to another owner fail Wallet::new.
    let other_keys = LocalShieldedKeys::new(
        ShieldedAddress {
            signing_pubkey: PublicKey::from_ed25519(&other.pubkey().to_bytes()),
            nullifier_pubkey: exported.nullifier_public_key,
            viewing_pubkey: ViewingKey::from_canonical_bytes(&exported.viewing_private_key)
                .unwrap()
                .pubkey(),
        },
        vec![ViewingKey::from_canonical_bytes(&exported.viewing_private_key).unwrap()],
        NullifierKey::from_secret(exported.nullifier_private_key),
    )
    .unwrap();
    assert_eq!(
        Wallet::new(signer.pubkey(), other_keys, client()).err(),
        Some(WalletError::InvalidWalletKeys)
    );

    // max_spend_inputs bounds.
    assert_eq!(
        open_wallet(&signer, &backend)
            .with_max_spend_inputs(0)
            .err(),
        Some(WalletError::InvalidMaxSpendInputs {
            max_inputs: 0,
            limit: MAX_SPEND_INPUTS
        })
    );
    assert_eq!(
        open_wallet(&signer, &backend)
            .with_max_spend_inputs(MAX_SPEND_INPUTS + 1)
            .err(),
        Some(WalletError::InvalidMaxSpendInputs {
            max_inputs: MAX_SPEND_INPUTS + 1,
            limit: MAX_SPEND_INPUTS
        })
    );
}

#[test]
fn asset_discovery_during_scan_and_spl_deposit_protocol_config_checks() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    // Registered SPL mint discovered once during scan, cached afterwards.
    let token = Mint::new(Pubkey::new_unique(), 2);
    register_spl_mint(&backend, token.asset, token.asset_id, true);
    add_deposit_utxo(&backend, &wallet, token, 5_000, 1, 5);

    let first = wallet.scan().unwrap();
    assert_eq!(first.balance(token.asset), 5_000);
    assert_eq!(backend.state().program_accounts_calls, 1);

    let second = wallet.scan().unwrap();
    assert_eq!(second.balance(token.asset), 5_000);
    assert_eq!(backend.state().program_accounts_calls, 1);

    // Zero deposit amount rejected.
    assert_eq!(
        wallet
            .prepare_deposit(deposit_of(None, 0), None, None, None)
            .err(),
        Some(WalletError::AmountZero)
    );

    // Non-token-program mint rejected.
    let bogus_mint = Pubkey::new_unique();
    backend.state().accounts.insert(
        bogus_mint,
        Account {
            lamports: 1,
            data: vec![],
            owner: Pubkey::new_unique(),
            executable: false,
            rent_epoch: 0,
        },
    );
    assert_eq!(
        wallet
            .prepare_deposit(deposit_of(Some(bogus_mint), 100), None, None, None)
            .err(),
        Some(WalletError::AssetNotSupported { mint: bogus_mint })
    );

    // Unregistered SPL mint: refused when protocol config is authority-only, allowed when
    // permissionless or when owner is protocol authority.
    let new_mint = Pubkey::new_unique();
    register_spl_mint(&backend, new_mint, 3, false);
    set_protocol_config(&backend, Pubkey::new_unique(), false);
    assert_eq!(
        wallet
            .prepare_deposit(deposit_of(Some(new_mint), 100), None, None, None)
            .err(),
        Some(WalletError::AssetNotSupported { mint: new_mint })
    );

    set_protocol_config(&backend, Pubkey::new_unique(), true);
    let pending = wallet
        .prepare_deposit(deposit_of(Some(new_mint), 100), None, None, Some(9_000))
        .unwrap();
    assert_eq!(
        pending.operation(),
        &Operation::Deposit {
            depositor: signer.pubkey(),
            deposits: deposit_of(Some(new_mint), 100),
            created_spl_interfaces: vec![new_mint],
        }
    );
    assert_eq!(pending.priority_fee_lamports(), 9_000);

    // Already registered SPL mint skips CreateSplInterface.
    let reg_deposit = wallet
        .prepare_deposit(deposit_of(Some(token.asset), 250), None, None, None)
        .unwrap();
    assert_eq!(
        reg_deposit.operation(),
        &Operation::Deposit {
            depositor: signer.pubkey(),
            deposits: deposit_of(Some(token.asset), 250),
            created_spl_interfaces: Vec::new(),
        }
    );
}

#[test]
fn deposit_takes_a_sponsor_another_depositor_and_several_assets() {
    let signer = Keypair::new();
    let depositor = Pubkey::new_unique();
    let sponsor = Pubkey::new_unique();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let token = Mint::new(Pubkey::new_unique(), 2);
    register_spl_mint(&backend, token.asset, token.asset_id, true);

    // By default the owner deposits its own funds and pays the fee.
    let own = wallet
        .prepare_deposit(deposit_of(None, 1_000), None, None, None)
        .unwrap();
    assert_eq!(own.signers(), &[signer.pubkey()]);

    // A sponsor pays the fee: it signs first, the owner beside it.
    let sponsored = wallet
        .prepare_deposit(deposit_of(None, 1_000), None, Some(sponsor), None)
        .unwrap();
    assert_eq!(sponsored.fee_payer(), sponsor);
    assert_eq!(sponsored.signers(), &[sponsor, signer.pubkey()]);

    // Another account's funds, SOL and a token in one deposit, into this
    // wallet's private balance. The owner is no part of the transaction.
    let deposits = vec![
        DepositAmount::new(None, 700),
        DepositAmount::new(Some(token.asset), 250),
    ];
    let pending = wallet
        .prepare_deposit(deposits.clone(), Some(depositor), Some(sponsor), None)
        .unwrap();
    assert_eq!(
        pending.operation(),
        &Operation::Deposit {
            depositor,
            deposits: deposits.clone(),
            created_spl_interfaces: Vec::new(),
        }
    );
    assert_eq!(pending.signers(), &[sponsor, depositor]);
    let keys = pending.message().static_account_keys();
    assert!(!keys.contains(&signer.pubkey()));
    let token_program = Pubkey::new_from_array(SPL_TOKEN_PROGRAM_ID);
    let depositors_tokens =
        pda::associated_token_address_with_program(&depositor, &token.asset, &token_program);
    assert!(keys.contains(&depositors_tokens));

    // With no fee payer named, the depositor pays.
    let unsponsored = wallet
        .prepare_deposit(deposits.clone(), Some(depositor), None, None)
        .unwrap();
    assert_eq!(unsponsored.signers(), &[depositor]);

    // The same instructions with no message, and nothing kept of them.
    let kept = wallet.state().pending.len();
    let built = wallet
        .deposit_instructions(deposits.clone(), Some(depositor))
        .unwrap();
    assert_eq!(wallet.state().pending.len(), kept);
    assert_eq!(built.depositor, depositor);
    assert_eq!(built.deposits, deposits);
    assert!(built.created_spl_interfaces.is_empty());
    let [deposit] = built.instructions.as_slice() else {
        panic!("one instruction, got {}", built.instructions.len());
    };
    assert_eq!(deposit.program_id, PROGRAM_ID_PUBKEY);
    let signers: Vec<Pubkey> = deposit
        .accounts
        .iter()
        .filter(|meta| meta.is_signer)
        .map(|meta| meta.pubkey)
        .collect();
    assert_eq!(signers, [depositor]);
    let compiled = pending.message().instructions().last().unwrap();
    let compiled_accounts: Vec<Pubkey> = compiled
        .accounts
        .iter()
        .map(|&index| keys[usize::from(index)])
        .collect();
    let built_accounts: Vec<Pubkey> = deposit.accounts.iter().map(|meta| meta.pubkey).collect();
    assert_eq!(compiled_accounts, built_accounts);

    // The outputs are the SDK's: each is tagged with the recipient's signing
    // key, as every client's deposit is, and owned by this wallet's address.
    let data = spr_interface::instruction::DepositIxData::deserialize(&deposit.data[1..]).unwrap();
    let address = wallet.shielded_address();
    assert_eq!(data.deposits.len(), 2);
    for output in &data.deposits {
        assert_eq!(output.view_tag, address.confidential_view_tag().unwrap());
        assert_eq!(output.owner, address.owner_hash().unwrap());
    }
    assert_eq!(compiled.data, deposit.data);

    // A mint the pool has not registered: the depositor creates its
    // interface, and it is the depositor the protocol's rule is asked about.
    let new_mint = Pubkey::new_unique();
    register_spl_mint(&backend, new_mint, 3, false);
    set_protocol_config(&backend, depositor, false);
    let creating = wallet
        .deposit_instructions(deposit_of(Some(new_mint), 100), Some(depositor))
        .unwrap();
    assert_eq!(creating.created_spl_interfaces, [new_mint]);
    assert_eq!(creating.instructions.len(), 2);
    assert_eq!(
        creating.instructions[0].accounts[0],
        AccountMeta::new(depositor, true)
    );
    assert_eq!(
        wallet
            .deposit_instructions(deposit_of(Some(new_mint), 100), None)
            .err(),
        Some(WalletError::AssetNotSupported { mint: new_mint })
    );

    // What a deposit refuses: no entry, an empty one, an asset named twice
    // (SOL by either name), and more assets than the pool takes at once.
    assert!(matches!(
        wallet.prepare_deposit(Vec::new(), None, None, None).err(),
        Some(WalletError::Client { .. })
    ));
    assert_eq!(
        wallet
            .prepare_deposit(
                vec![
                    DepositAmount::new(None, 5),
                    DepositAmount::new(Some(token.asset), 0)
                ],
                None,
                None,
                None
            )
            .err(),
        Some(WalletError::AmountZero)
    );
    assert_eq!(
        wallet
            .prepare_deposit(
                vec![
                    DepositAmount::new(None, 5),
                    DepositAmount::new(Some(SOL_MINT), 6)
                ],
                None,
                None,
                None
            )
            .err(),
        Some(WalletError::DuplicateDepositAsset { mint: SOL_MINT })
    );
    assert_eq!(
        wallet
            .prepare_deposit(
                vec![
                    DepositAmount::new(Some(token.asset), 5),
                    DepositAmount::new(Some(token.asset), 6)
                ],
                None,
                None,
                None
            )
            .err(),
        Some(WalletError::DuplicateDepositAsset { mint: token.asset })
    );
    let reads = backend.state().program_accounts_calls;
    let six: Vec<DepositAmount> = (0..6)
        .map(|_| DepositAmount::new(Some(Pubkey::new_unique()), 1))
        .collect();
    assert!(matches!(
        wallet.prepare_deposit(six, None, None, None).err(),
        Some(WalletError::Client { .. })
    ));
    assert_eq!(backend.state().program_accounts_calls, reads);
}

#[test]
fn registration_status_and_prepare_registration_and_merging() {
    let signer = Keypair::new();
    let payer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    assert_eq!(
        wallet.registration_status().unwrap(),
        RegistrationStatus::NotRegistered
    );
    let pending = wallet
        .prepare_registration(true, Some(payer.pubkey()), Some(4_200))
        .unwrap()
        .unwrap();
    assert_eq!(
        pending.operation(),
        &Operation::Registration {
            enable_merging: true
        }
    );
    assert_eq!(pending.signers(), &[payer.pubkey(), signer.pubkey()]);
    assert_eq!(pending.fee_payer(), payer.pubkey());
    assert_eq!(pending.priority_fee_lamports(), 4_200);

    // Registered with merging disabled.
    register_user(
        &backend,
        signer.pubkey(),
        &wallet.shielded_address(),
        false,
        true,
    );
    assert_eq!(
        wallet.registration_status().unwrap(),
        RegistrationStatus::Registered {
            merging_enabled: false
        }
    );
    assert!(wallet
        .prepare_registration(false, None, None)
        .unwrap()
        .is_none());
    assert!(wallet.prepare_merging(false, None, None).unwrap().is_none());
    let opt_in = wallet.prepare_merging(true, None, None).unwrap().unwrap();
    assert_eq!(opt_in.operation(), &Operation::Merging { enabled: true });
    assert_eq!(opt_in.signers(), &[signer.pubkey()]);

    // A sponsor pays the opt-in's fee; the owner still signs for its record.
    let sponsored = wallet
        .prepare_merging(true, Some(payer.pubkey()), Some(4_200))
        .unwrap()
        .unwrap();
    assert_eq!(sponsored.operation(), &Operation::Merging { enabled: true });
    assert_eq!(sponsored.signers(), &[payer.pubkey(), signer.pubkey()]);
    assert_eq!(sponsored.fee_payer(), payer.pubkey());
    assert_eq!(sponsored.priority_fee_lamports(), 4_200);

    // Registered with merging enabled.
    register_user(
        &backend,
        signer.pubkey(),
        &wallet.shielded_address(),
        true,
        true,
    );
    assert_eq!(
        wallet.registration_status().unwrap(),
        RegistrationStatus::Registered {
            merging_enabled: true
        }
    );
    assert!(wallet
        .prepare_merging(true, Some(payer.pubkey()), None)
        .unwrap()
        .is_none());
    let opt_out = wallet.prepare_merging(false, None, None).unwrap().unwrap();
    assert_eq!(opt_out.operation(), &Operation::Merging { enabled: false });

    // Conflict when record publishes different keys.
    let other_wallet = open_wallet(&Keypair::new(), &backend);
    register_user(
        &backend,
        signer.pubkey(),
        &other_wallet.shielded_address(),
        true,
        true,
    );
    assert_eq!(
        wallet.registration_status().unwrap(),
        RegistrationStatus::Conflict
    );
    assert_eq!(
        wallet.prepare_registration(false, None, None).err(),
        Some(WalletError::RegistrationConflict {
            owner: signer.pubkey()
        })
    );
}

#[test]
fn scan_projections_account_for_reservations_and_max_spend_inputs() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend)
        .with_max_spend_inputs(2)
        .unwrap();

    let n1 = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    let _n2 = add_deposit_utxo(&backend, &wallet, Mint::SOL, 2_000, 2, 3);
    let _n3 = add_deposit_utxo(&backend, &wallet, Mint::SOL, 3_000, 3, 4);

    let before = wallet.scan().unwrap();
    assert_eq!(before.balance(SOL_MINT), 6_000);
    assert_eq!(before.spendable_utxos().len(), 3);
    // Capped at 2 inputs: largest two are 3_000 + 2_000 = 5_000.
    assert_eq!(before.max_spendable(SOL_MINT, 1), 5_000);
    assert_eq!(before.activity().len(), 3);
    assert!(before.activity()[0].slot >= before.activity()[2].slot);

    // Reserve n1 (1_000): reserved shows 1_000, spendable_utxos drops to 2.
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![n1],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 1_000,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let during = wallet.scan().unwrap();
    let sol = during
        .balances()
        .into_iter()
        .find(|b| b.mint == SOL_MINT)
        .unwrap();
    assert_eq!(sol.amount, 6_000);
    assert_eq!(sol.reserved, 1_000);
    assert_eq!(sol.utxo_count, 3);
    assert_eq!(during.spendable_utxos().len(), 2);
    assert_eq!(during.max_spendable(SOL_MINT, 1), 5_000);

    wallet.cancel(pending.id()).unwrap();
    let after = wallet.scan().unwrap();
    assert_eq!(after.balances()[0].reserved, 0);
    assert_eq!(after.spendable_utxos().len(), 3);
}

#[test]
fn prepare_spend_validates_payments_and_verifies_recipient_across_rpc_and_indexer() {
    let signer = Keypair::new();
    let recipient = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let recipient_wallet = open_wallet(&recipient, &backend);

    assert_eq!(
        wallet.prepare_spend(None, Vec::new(), None, None).err(),
        Some(WalletError::NoPayments)
    );
    assert_eq!(
        wallet
            .prepare_spend(
                None,
                vec![Payment::Public {
                    recipient: recipient.pubkey(),
                    amount: 0,
                }],
                None,
                None,
            )
            .err(),
        Some(WalletError::AmountZero)
    );

    // Unregistered recipient rejected before scanning/proving.
    assert_eq!(
        wallet
            .prepare_spend(
                None,
                vec![Payment::Private {
                    recipient: recipient.pubkey(),
                    amount: 500,
                }],
                None,
                None,
            )
            .err(),
        Some(WalletError::RecipientNotRegistered {
            recipient: recipient.pubkey()
        })
    );

    // RPC and indexer disagree on recipient shielded keys -> rejected.
    register_user(
        &backend,
        recipient.pubkey(),
        &recipient_wallet.shielded_address(),
        false,
        false,
    );
    assert_eq!(
        wallet
            .prepare_spend(
                None,
                vec![Payment::Private {
                    recipient: recipient.pubkey(),
                    amount: 500,
                }],
                None,
                None,
            )
            .err(),
        Some(WalletError::RecipientKeysMismatch {
            recipient: recipient.pubkey()
        })
    );
}

#[test]
fn a_shielded_address_is_paid_as_given_without_the_registry() {
    let signer = Keypair::new();
    let recipient = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let address = open_wallet(&recipient, &backend).shielded_address();
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 5_000, 1, 2);
    let proved = Arc::new(Mutex::new(0));
    let counter = Arc::clone(&proved);
    backend.state().prover_hook = Some(Arc::new(move |request| {
        if request.url.contains("/prove/") {
            *counter.lock().unwrap() += 1;
        }
        Ok(invalid_proof_response(request))
    }));
    let pay = |payment: Payment| wallet.prepare_spend(None, vec![payment], None, None);
    let by_account = Payment::Private {
        recipient: recipient.pubkey(),
        amount: 1_000,
    };
    let by_address = Payment::Shielded {
        recipient: address,
        amount: 1_000,
    };
    assert_eq!(by_address.recipient(), None);
    assert_eq!(by_address.amount(), 1_000);

    // The account is not registered: it cannot be paid by its account, and
    // nothing is proved for it.
    assert_eq!(
        pay(by_account.clone()).err(),
        Some(WalletError::RecipientNotRegistered {
            recipient: recipient.pubkey()
        })
    );
    assert_eq!(*proved.lock().unwrap(), 0);

    // Its shielded address is paid as given: the spend is built and reaches
    // the prover, whose proof this harness cannot make valid.
    assert_eq!(
        pay(by_address.clone()).err(),
        Some(WalletError::ProofInvalid)
    );
    assert_eq!(*proved.lock().unwrap(), 1);
    assert_eq!(wallet.scan().unwrap().balances()[0].reserved, 0);

    // A registry whose two readings disagree stops a payment by account,
    // and has no say in one by address.
    register_user(&backend, recipient.pubkey(), &address, false, false);
    assert_eq!(
        pay(by_account).err(),
        Some(WalletError::RecipientKeysMismatch {
            recipient: recipient.pubkey()
        })
    );
    assert_eq!(pay(by_address).err(), Some(WalletError::ProofInvalid));
    assert_eq!(*proved.lock().unwrap(), 2);

    // An address counts as a private output, as an account's does.
    assert_eq!(
        wallet
            .prepare_spend(
                None,
                vec![Payment::Shielded {
                    recipient: address,
                    amount: 0,
                }],
                None,
                None,
            )
            .err(),
        Some(WalletError::AmountZero)
    );
}

#[test]
fn a_handed_shielded_address_is_checked_against_the_registry_on_both_servers() {
    use crate::RegisteredAddress;
    let recipient = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&Keypair::new(), &backend);
    let address = open_wallet(&recipient, &backend).shielded_address();
    let owner = recipient.pubkey();
    let mismatch = Err(WalletError::RecipientKeysMismatch { recipient: owner });

    // Nobody registered the account: there is nothing to compare with.
    assert_eq!(
        wallet.check_shielded_address(&address),
        Ok(RegisteredAddress::NotRegistered)
    );

    // The record publishes the address's keys.
    register_user(&backend, owner, &address, false, true);
    assert_eq!(
        wallet.check_shielded_address(&address),
        Ok(RegisteredAddress::Current)
    );

    // An address kept from before the owner rotated its viewing key: the
    // check names the one the record publishes now, for the same account.
    let stale = ShieldedAddress {
        viewing_pubkey: wallet.shielded_address().viewing_pubkey,
        ..address
    };
    assert_eq!(
        wallet.check_shielded_address(&stale),
        Ok(RegisteredAddress::Replaced { current: address })
    );

    // The indexer holds other keys than the RPC: neither answer is given,
    // for the address that matches the RPC or for the one that does not.
    register_user(&backend, owner, &address, false, false);
    assert_eq!(wallet.check_shielded_address(&address), mismatch);
    assert_eq!(wallet.check_shielded_address(&stale), mismatch);

    // A record only one of them has is no answer either.
    backend.state().user_records.insert(owner, None);
    assert_eq!(wallet.check_shielded_address(&address), mismatch);
    let (record, _) = user_record_pda(&owner);
    let kept = backend.state().accounts.remove(&record).unwrap();
    assert_eq!(
        wallet.check_shielded_address(&address),
        Ok(RegisteredAddress::NotRegistered)
    );
    backend.state().accounts.insert(record, kept);
    register_user(&backend, owner, &address, false, true);
    backend.state().accounts.remove(&record);
    assert_eq!(wallet.check_shielded_address(&address), mismatch);
}

#[test]
fn prepare_spend_rejects_invalid_proof_and_releases_reserved_inputs() {
    let signer = Keypair::new();
    let recipient = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let recipient_wallet = open_wallet(&recipient, &backend);
    register_user(
        &backend,
        recipient.pubkey(),
        &recipient_wallet.shielded_address(),
        false,
        true,
    );
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 5_000, 1, 2);

    // Default mock prover returns bogus Groth16 proof -> ProofInvalid AND PreparingGuard frees inputs.
    let err = wallet
        .prepare_spend(
            None,
            vec![Payment::Private {
                recipient: recipient.pubkey(),
                amount: 1_000,
            }],
            None,
            None,
        )
        .unwrap_err();
    assert_eq!(err, WalletError::ProofInvalid);
    assert_eq!(wallet.scan().unwrap().balances()[0].reserved, 0);

    // Malformed proof maps to ProofMalformed and also releases inputs.
    backend.state().prover_hook = Some(Arc::new(|_| {
        Ok(HttpResponse {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: b"not json".to_vec(),
        })
    }));
    let err = wallet
        .prepare_spend(
            None,
            vec![Payment::Private {
                recipient: recipient.pubkey(),
                amount: 1_000,
            }],
            None,
            None,
        )
        .unwrap_err();
    assert_eq!(err, WalletError::ProofMalformed);
    assert_eq!(wallet.scan().unwrap().balances()[0].reserved, 0);
}

#[test]
fn concurrent_prepare_spend_blocks_double_selection_and_picks_disjoint_utxos() {
    let signer = Keypair::new();
    let recipient = Keypair::new();
    let backend = MockBackend::new();
    let wallet = Arc::new(open_wallet(&signer, &backend));
    let recipient_wallet = open_wallet(&recipient, &backend);
    register_user(
        &backend,
        recipient.pubkey(),
        &recipient_wallet.shielded_address(),
        false,
        true,
    );
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);

    // Single UTXO: Thread 1 holds it in Preparing while paused in the prover;
    // Thread 2 must fail with UtxosReserved instead of double-selecting it.
    let entered = Arc::new(Barrier::new(2));
    let release = Arc::new(Barrier::new(2));
    {
        let entered = Arc::clone(&entered);
        let release = Arc::clone(&release);
        backend.state().prover_hook = Some(Arc::new(move |req| {
            entered.wait();
            release.wait();
            Ok(invalid_proof_response(req))
        }));
    }

    let w1 = Arc::clone(&wallet);
    let r = recipient.pubkey();
    let first = std::thread::spawn(move || {
        w1.prepare_spend(
            None,
            vec![Payment::Private {
                recipient: r,
                amount: 1_000,
            }],
            None,
            None,
        )
    });
    entered.wait();
    assert_eq!(
        wallet
            .prepare_spend(
                None,
                vec![Payment::Private {
                    recipient: recipient.pubkey(),
                    amount: 1_000,
                }],
                None,
                None,
            )
            .err(),
        Some(WalletError::UtxosReserved { amount: 1_000 })
    );
    release.wait();
    assert_eq!(first.join().unwrap().err(), Some(WalletError::ProofInvalid));

    // Add a second UTXO: two concurrent prepares both reach the prover with disjoint reservations.
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 2, 3);
    let both_proving = Arc::new(Barrier::new(2));
    {
        let both_proving = Arc::clone(&both_proving);
        backend.state().prover_hook = Some(Arc::new(move |req| {
            both_proving.wait();
            Ok(invalid_proof_response(req))
        }));
    }
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let w = Arc::clone(&wallet);
            let r = recipient.pubkey();
            std::thread::spawn(move || {
                w.prepare_spend(
                    None,
                    vec![Payment::Private {
                        recipient: r,
                        amount: 1_000,
                    }],
                    None,
                    None,
                )
            })
        })
        .collect();
    for handle in threads {
        assert_eq!(
            handle.join().unwrap().err(),
            Some(WalletError::ProofInvalid)
        );
    }
    // Both guards dropped cleanly.
    assert_eq!(wallet.state().pending.len(), 0);
}

#[test]
fn prepare_merge_validates_eligibility_registry_and_expiry() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    // Fewer than 2 UTXOs -> NothingToMerge.
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    assert_eq!(
        wallet.prepare_merge(None, None, None, None).err(),
        Some(WalletError::NothingToMerge { mint: SOL_MINT })
    );

    // Two UTXOs, no user record -> MergingDisabled.
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 2_000, 2, 3);
    assert_eq!(
        wallet.prepare_merge(None, None, None, None).err(),
        Some(WalletError::MergingDisabled)
    );

    // User record exists with merging disabled -> MergingDisabled.
    register_user(
        &backend,
        signer.pubkey(),
        &wallet.shielded_address(),
        false,
        true,
    );
    assert_eq!(
        wallet.prepare_merge(None, None, None, None).err(),
        Some(WalletError::MergingDisabled)
    );

    // User record has mismatched keys -> RegistrationConflict.
    let other_wallet = open_wallet(&Keypair::new(), &backend);
    register_user(
        &backend,
        signer.pubkey(),
        &other_wallet.shielded_address(),
        true,
        true,
    );
    assert_eq!(
        wallet.prepare_merge(None, None, None, None).err(),
        Some(WalletError::RegistrationConflict {
            owner: signer.pubkey()
        })
    );

    // Merge expiry is ~10 minutes ahead.
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let exp = merge_expiry();
    assert!((now + 600..=now + 602).contains(&exp), "{exp} vs {now}");
}

#[test]
fn v1_size_check_rejects_oversized_messages() {
    let payer = Pubkey::new_unique();
    let ix = Instruction {
        program_id: Pubkey::new_unique(),
        accounts: vec![AccountMeta::new(payer, true)],
        data: vec![0u8; 4_200],
    };
    let message = compile_message(
        &payer,
        &[ix],
        Hash::new_from_array([1; 32]),
        ComputeBudgetConfig::for_instruction_count(1),
    )
    .unwrap();
    assert_eq!(
        check_v1_size(&message),
        Err(WalletError::TransactionTooLarge)
    );
}

#[test]
fn cancel_frees_inputs_invalidates_handle_and_rejects_cross_wallet_ids() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet_a = open_wallet(&signer, &backend);
    let wallet_b = open_wallet(&signer, &backend);

    let pending = prepare_reserved_tx(
        &wallet_a,
        signer.pubkey(),
        None,
        vec![[0xaa; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 500,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    assert!(wallet_a.state().reserved_nullifiers().contains(&[0xaa; 32]));

    // Cross-wallet handle rejected everywhere.
    assert_eq!(
        wallet_b.cancel(pending.id()),
        Err(WalletError::UnknownPendingTransaction)
    );
    assert_eq!(
        wallet_b.submit(pending.id(), &[]),
        Err(WalletError::UnknownPendingTransaction)
    );
    assert_eq!(
        wallet_b.reconcile(pending.id()),
        Err(WalletError::UnknownPendingTransaction)
    );

    // Cancel frees reservation and invalidates handle.
    wallet_a.cancel(pending.id()).unwrap();
    assert!(wallet_a.state().reserved_nullifiers().is_empty());
    assert_eq!(
        wallet_a.cancel(pending.id()),
        Err(WalletError::UnknownPendingTransaction)
    );
    let sig = signer.sign_message(&pending.message_bytes());
    assert_eq!(
        wallet_a.submit(pending.id(), &[sig]),
        Err(WalletError::UnknownPendingTransaction)
    );
}

#[test]
fn submit_verifies_signatures_before_mutating_state_and_handles_preflight_and_chain_failures() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x11; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 1_000,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );

    // Invalid count and invalid signature keep entry in Prepared and send nothing.
    assert_eq!(
        wallet.submit(pending.id(), &[]),
        Err(WalletError::SignatureCountMismatch {
            expected: 1,
            got: 0
        })
    );
    assert_eq!(
        wallet.submit(pending.id(), &[Signature::from([7; 64])]),
        Err(WalletError::SignatureInvalid)
    );
    assert!(backend.state().sent_transactions.is_empty());
    assert!(wallet.state().reserved_nullifiers().contains(&[0x11; 32]));

    // Preflight refusal (not AlreadyProcessed) releases inputs and invalidates handle.
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(solana_rpc_tx_error(
            ChainError::InsufficientFundsForFee,
        )));
    let sig = signer.sign_message(&pending.message_bytes());
    assert!(matches!(
        wallet.submit(pending.id(), &[sig]),
        Err(WalletError::Client { .. })
    ));
    assert!(wallet.state().reserved_nullifiers().is_empty());
    assert_eq!(
        wallet.submit(pending.id(), &[sig]),
        Err(WalletError::UnknownPendingTransaction)
    );

    // Confirmed on-chain execution failure (NullifierAlreadyQueued) releases inputs & maps error.
    let pending2 = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x22; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 1_000,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Ok(confirmed_status(
            SLOT,
            Some(ChainError::InstructionError(
                0,
                InstructionError::Custom(ShieldedPoolError::NullifierAlreadyQueued as u32),
            )),
        )));
    let sig2 = signer.sign_message(&pending2.message_bytes());
    assert_eq!(
        wallet.submit(pending2.id(), &[sig2]),
        Err(WalletError::UtxosAlreadySpent)
    );
    assert!(wallet.state().reserved_nullifiers().is_empty());
}

#[test]
fn unknown_outcome_and_blockhash_expiry_preserve_reservations_until_reconciled() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    // Case 1: RPC transport failure + blockhash already expired -> Unknown, reservation KEPT.
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x33; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 1_000,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pending.message_bytes());
    {
        let mut state = backend.state();
        state.block_height = LAST_VALID_BLOCK_HEIGHT + 50; // expired!
        state
            .send_results
            .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    }
    let outcome = wallet.submit(pending.id(), &[sig]).unwrap();
    assert!(matches!(
        outcome,
        TransactionOutcome::Unknown { signature, .. } if signature == sig
    ));
    assert!(!outcome.is_final());
    // Inputs MUST remain reserved; cancel and duplicate submit MUST be refused.
    assert!(wallet.state().reserved_nullifiers().contains(&[0x33; 32]));
    assert!(matches!(
        wallet.cancel(pending.id()),
        Err(WalletError::InvalidPendingState(_))
    ));
    assert!(matches!(
        wallet.submit(pending.id(), &[sig]),
        Err(WalletError::InvalidPendingState(_))
    ));

    // Later RPC history confirms and indexer indexes it -> reconcile settles and frees reservation!
    {
        let mut state = backend.state();
        state
            .history_statuses
            .entry(sig)
            .or_default()
            .push_back(Ok(Some(confirmed_status(SLOT, None))));
        state
            .indexed_by_sig
            .insert(sig, indexed_response(SLOT, SLOT, sig));
    }
    assert_eq!(
        wallet.reconcile(pending.id()).unwrap(),
        TransactionOutcome::Indexed {
            signature: sig,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().is_empty());

    // Case 2: AlreadyProcessed on preflight is NOT treated as failure -> stays Submitted.
    let pending2 = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x44; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 1_000,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig2 = signer.sign_message(&pending2.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(solana_rpc_tx_error(
            ChainError::AlreadyProcessed,
        )));
    backend
        .state()
        .history_statuses
        .entry(sig2)
        .or_default()
        .push_back(Ok(Some(processed_status(SLOT))));
    let outcome2 = wallet.submit(pending2.id(), &[sig2]).unwrap();
    assert!(matches!(outcome2, TransactionOutcome::Unknown { .. }));
    assert!(wallet.state().reserved_nullifiers().contains(&[0x44; 32]));
}

#[test]
fn confirmed_is_distinguished_from_indexed_and_non_pool_settles_on_confirm() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    // Non-pool tx (Registration) settles immediately to Confirmed without indexer.
    let reg = wallet
        .prepare_registration(false, None, None)
        .unwrap()
        .unwrap();
    let reg_sig = signer.sign_message(&reg.message_bytes());
    assert_eq!(
        wallet.submit(reg.id(), &[reg_sig]).unwrap(),
        TransactionOutcome::Confirmed {
            signature: reg_sig,
            slot: SLOT,
        }
    );
    assert!(wallet.state().pending.is_empty());

    // Pool tx confirmed on RPC, indexer has NOT indexed it (or has context.slot < tx.slot):
    // returns PendingIndexing, keeps state=Confirmed and keeps reservation held.
    let pool_tx = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x55; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 500,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pool_tx.message_bytes());
    backend
        .state()
        .indexed_by_sig
        .insert(sig, indexed_response(SLOT - 1, SLOT, sig));
    assert_eq!(
        wallet.submit(pool_tx.id(), &[sig]).unwrap(),
        TransactionOutcome::PendingIndexing {
            signature: sig,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().contains(&[0x55; 32]));
    assert!(matches!(
        wallet.cancel(pool_tx.id()),
        Err(WalletError::InvalidPendingState(_))
    ));

    // Once indexer catches up to SLOT, reconcile finishes without needing RPC history again.
    backend
        .state()
        .indexed_by_sig
        .insert(sig, indexed_response(SLOT, SLOT, sig));
    assert_eq!(
        wallet.reconcile(pool_tx.id()).unwrap(),
        TransactionOutcome::Indexed {
            signature: sig,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().is_empty());
}

#[test]
fn external_signing_partial_full_and_stateless_signature_reconciliation() {
    let owner = Keypair::new();
    let sponsor = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&owner, &backend);

    // Two-signer transaction: sponsor pays fees, owner signs partially -> External state.
    let pending = prepare_reserved_tx(
        &wallet,
        sponsor.pubkey(),
        Some(owner.pubkey()),
        vec![[0x66; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 2_000,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let msg = pending.message_bytes();
    let owner_sig = owner.sign_message(&msg);
    let sponsor_sig = sponsor.sign_message(&msg);

    // Duplicate or non-signer signatures fail and keep Prepared.
    assert_eq!(
        wallet.signed_transaction(
            pending.id(),
            &[(owner.pubkey(), owner_sig), (owner.pubkey(), owner_sig)]
        ),
        Err(WalletError::SignatureInvalid)
    );
    let stranger = Keypair::new();
    assert_eq!(
        wallet.signed_transaction(
            pending.id(),
            &[(stranger.pubkey(), stranger.sign_message(&msg))]
        ),
        Err(WalletError::SignatureInvalid)
    );

    // Partial signing (owner only) exports wire with empty fee-payer slot and moves to External.
    let wire = wallet
        .signed_transaction(pending.id(), &[(owner.pubkey(), owner_sig)])
        .unwrap();
    let decoded: VersionedTransaction = wincode::deserialize(&wire).unwrap();
    assert_eq!(decoded.signatures, [Signature::default(), owner_sig]);
    assert!(matches!(
        wallet.cancel(pending.id()),
        Err(WalletError::InvalidPendingState(_))
    ));
    assert!(matches!(
        wallet.submit(pending.id(), &[sponsor_sig, owner_sig]),
        Err(WalletError::InvalidPendingState(_))
    ));
    assert!(matches!(
        wallet.reconcile(pending.id()),
        Err(WalletError::InvalidPendingState(_))
    ));

    // Reconciling External rejects a signature not made by the fee payer over the message.
    assert_eq!(
        wallet.reconcile(ReconcileTarget::External {
            id: pending.id(),
            signature: owner_sig,
        }),
        Err(WalletError::SignatureInvalid)
    );

    // Sponsor broadcasts and confirms; ReconcileTarget::External settles and frees reservation.
    {
        let mut state = backend.state();
        state
            .history_statuses
            .entry(sponsor_sig)
            .or_default()
            .push_back(Ok(Some(confirmed_status(SLOT, None))));
        state
            .indexed_by_sig
            .insert(sponsor_sig, indexed_response(SLOT, SLOT, sponsor_sig));
    }
    assert_eq!(
        wallet
            .reconcile(ReconcileTarget::External {
                id: pending.id(),
                signature: sponsor_sig,
            })
            .unwrap(),
        TransactionOutcome::Indexed {
            signature: sponsor_sig,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().is_empty());

    // Stateless post-restart reconciliation by raw signature works directly.
    assert_eq!(
        wallet
            .reconcile(ReconcileTarget::Signature {
                signature: sponsor_sig,
                last_valid_block_height: Some(0),
                needs_indexing: true,
            })
            .unwrap(),
        TransactionOutcome::Indexed {
            signature: sponsor_sig,
            slot: SLOT,
        }
    );
}

#[test]
fn submitting_guard_transitions_to_submitted_on_panic() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x77; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 500,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pending.message_bytes());
    backend.state().send_results.push_back(SendBehavior::Panic);

    // Blocking RPC panic is caught on the client pool and treated as an unknown outcome,
    // leaving the entry in Submitted with its reservation intact.
    let outcome = wallet.submit(pending.id(), &[sig]).unwrap();
    assert!(matches!(outcome, TransactionOutcome::Unknown { .. }));
    assert!(wallet.state().reserved_nullifiers().contains(&[0x77; 32]));
    assert!(matches!(
        wallet.state().pending.get(&pending.id()).unwrap().state,
        PendingState::Submitted { signature, .. } if signature == sig
    ));

    // Reconcile recovers once RPC confirms + indexer indexes it.
    {
        let mut state = backend.state();
        state
            .history_statuses
            .entry(sig)
            .or_default()
            .push_back(Ok(Some(confirmed_status(SLOT, None))));
        state
            .indexed_by_sig
            .insert(sig, indexed_response(SLOT, SLOT, sig));
    }
    assert_eq!(
        wallet.reconcile(pending.id()).unwrap(),
        TransactionOutcome::Indexed {
            signature: sig,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().is_empty());

    // Direct unwind test for SubmittingGuard: dropping without disarm transitions Submitting -> Submitted.
    let direct = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![[0x79; 32]],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 500,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    wallet.state().pending.get_mut(&direct.id()).unwrap().state =
        PendingState::Submitting { signature: sig };
    let unwound = catch_unwind(AssertUnwindSafe(|| {
        let _guard = crate::pending::SubmittingGuard::new(&wallet, direct.id(), sig);
        panic!("simulated unwind");
    }));
    assert!(unwound.is_err());
    assert!(matches!(
        wallet.state().pending.get(&direct.id()).unwrap().state,
        PendingState::Submitted { signature, .. } if signature == sig
    ));
    assert!(wallet.state().reserved_nullifiers().contains(&[0x79; 32]));

    // Also verify PreparingGuard removes entry on drop without disarm.
    let id = wallet.state().begin_preparing(wallet.id, vec![[0x88; 32]]);
    {
        let _guard = PreparingGuard::new(&wallet, id);
        assert!(wallet.state().reserved_nullifiers().contains(&[0x88; 32]));
    }
    assert!(!wallet.state().reserved_nullifiers().contains(&[0x88; 32]));
}

#[test]
fn api_key_query_parameters_are_redacted_from_client_errors() {
    let raw =
        "https://rpc.example/?api-key=super-secret&other=1 failed (https://ix/?api-key=second)";
    let masked = redact_api_keys(raw);
    assert!(!masked.contains("super-secret"), "{masked}");
    assert!(!masked.contains("second"), "{masked}");
    assert!(masked.contains("api-key=redacted&other=1"), "{masked}");
    assert!(masked.contains("api-key=redacted)"), "{masked}");

    let err: WalletError = ClientError::Rpc(raw.to_string()).into();
    let WalletError::Client { message } = err else {
        panic!("expected Client error");
    };
    assert!(!message.contains("super-secret"));
    assert!(!message.contains("second"));
}

#[test]
fn wallet_new_rejects_mismatched_nullifier_key() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let keys = LocalShieldedKeys::new(
        wallet.shielded_address(),
        vec![wallet.keys.viewing_key().clone()],
        NullifierKey::from_secret([42; 31]),
    )
    .unwrap();
    let client = test_client(&backend);
    assert_eq!(
        Wallet::new(signer.pubkey(), keys, client).err(),
        Some(WalletError::InvalidWalletKeys)
    );
}

#[test]
fn export_and_import_preserve_retired_viewing_keys() {
    use spr_transaction::keys::ShieldedKeys;

    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let new_view = ViewingKey::new();
    let keys = LocalShieldedKeys::new(
        ShieldedAddress {
            viewing_pubkey: new_view.pubkey(),
            ..wallet.shielded_address()
        },
        vec![new_view, wallet.keys.viewing_key().clone()],
        wallet.keys.nullifier_key().clone(),
    )
    .unwrap();
    let client = || test_client(&backend);
    let rotated = Wallet::new(signer.pubkey(), keys, client()).unwrap();
    let exported = rotated.export_keys();
    assert_eq!(exported.retired_viewing_private_keys.len(), 1);
    assert!(format!("{exported:?}").contains("<1 redacted>"));
    let reopened = Wallet::from_keys(signer.pubkey(), exported, client()).unwrap();
    assert_eq!(
        rotated.keys.viewing_public_keys(),
        reopened.keys.viewing_public_keys()
    );
}

#[test]
fn concurrent_prepare_rescans_when_reservation_settles_mid_scan() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = Arc::new(open_wallet(&signer, &backend));
    let n = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 1);
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![n],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pending.message_bytes());
    let entered = Arc::new(Barrier::new(2));
    let resume = Arc::new(Barrier::new(2));
    backend.state().pause_read = Some((Arc::clone(&entered), Arc::clone(&resume)));

    let w = Arc::clone(&wallet);
    let thread = std::thread::spawn(move || {
        w.prepare_spend(
            None,
            vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 100,
            }],
            None,
            None,
        )
    });
    entered.wait();

    // First spend confirms & indexes while second spend's scan is paused.
    backend.state().slot = SLOT + 1;
    backend.state().encrypted_utxos.clear();
    backend
        .state()
        .indexed_by_sig
        .insert(sig, indexed_response(SLOT + 1, SLOT + 1, sig));
    assert!(wallet.submit(pending.id(), &[sig]).unwrap().is_final());
    backend.state().prover_hook = Some(Arc::new(|_| {
        Err(ApiError::HttpClient(
            "reached prover with spent input".into(),
        ))
    }));
    resume.wait();

    let err = thread.join().unwrap().unwrap_err();
    assert!(
        matches!(
            err,
            WalletError::UtxosReserved { .. } | WalletError::InsufficientPrivateBalance { .. }
        ),
        "{err:?}"
    );
}

#[test]
fn submit_does_not_treat_processed_only_status_as_confirmed() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let reg = wallet
        .prepare_registration(false, None, None)
        .unwrap()
        .unwrap();
    let sig = signer.sign_message(&reg.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Ok(processed_status(SLOT)));

    let outcome = wallet.submit(reg.id(), &[sig]).unwrap();
    assert!(!outcome.is_final(), "{outcome:?}");
    assert!(matches!(outcome, TransactionOutcome::Unknown { .. }));
    assert!(matches!(
        wallet.state().pending.get(&reg.id()).unwrap().state,
        PendingState::Submitted { signature, .. } if signature == sig
    ));
}

#[test]
fn signature_recovery_distinguishes_non_pool_from_shielded_pool_transactions() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let reg = wallet
        .prepare_registration(false, None, None)
        .unwrap()
        .unwrap();
    let sig = signer.sign_message(&reg.message_bytes());
    drop(wallet);

    // Reopen fresh wallet (simulating restart) and reconcile with RPC confirmed status only.
    let wallet = open_wallet(&signer, &backend);
    backend
        .state()
        .history_statuses
        .entry(sig)
        .or_default()
        .push_back(Ok(Some(confirmed_status(SLOT, None))));

    // Non-pool transaction (Registration/Merging) settles immediately to Confirmed.
    assert_eq!(
        wallet
            .reconcile(ReconcileTarget::Signature {
                signature: sig,
                last_valid_block_height: None,
                needs_indexing: false,
            })
            .unwrap(),
        TransactionOutcome::Confirmed {
            signature: sig,
            slot: SLOT,
        }
    );

    // Shielded-pool transaction still waits for indexer persistence.
    assert_eq!(
        wallet
            .reconcile(ReconcileTarget::Signature {
                signature: sig,
                last_valid_block_height: None,
                needs_indexing: true,
            })
            .unwrap(),
        TransactionOutcome::PendingIndexing {
            signature: sig,
            slot: SLOT,
        }
    );
}

#[test]
fn unattested_spend_between_v1_and_v2_size_boundaries_reaches_prover() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    for seed in 1..=40 {
        add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, seed, 1);
    }
    let scan = wallet.scan().unwrap();
    let inputs: Vec<_> = scan.spendable_utxos().into_iter().cloned().collect();
    let payer = Keypair::new().pubkey();
    let payments: Vec<_> = (0..10)
        .map(|_| Payment::Public {
            recipient: Pubkey::new_unique(),
            amount: 3_901,
        })
        .collect();
    let mut tx =
        spr_transaction::instructions::transact::ConfidentialTransaction::new(inputs, payer)
            .unwrap();
    let mut settlements = Vec::new();
    for payment in &payments {
        settlements.push(
            tx.withdraw_to(
                SOL_MINT,
                payment.amount(),
                payment.recipient().unwrap(),
                None,
            )
            .unwrap(),
        );
    }
    let signed = spr_client::SignedPrivateTransaction {
        transaction: tx.encrypt(&wallet.keys).unwrap(),
        settlement_transfers: settlements,
    };
    let size = |attested: bool| {
        crate::prepare::placeholder_size(
            &signed,
            payer,
            &[],
            wallet.client.compute_budget(),
            attested,
        )
        .unwrap()
    };
    let v1 = size(false);
    let v2 = size(true);
    assert!(v1.fits() && !v2.fits(), "v1={v1:?}, v2={v2:?}");

    // Custom/unattested prover omits attestation in pre-prove sizing, so the 4,062-byte tx
    // reaches proof verification instead of failing early with TransactionTooLarge.
    let err = wallet
        .prepare_spend(None, payments, Some(payer), None)
        .unwrap_err();
    assert_eq!(err, WalletError::ProofInvalid, "v1={v1:?}, v2={v2:?}");
}

#[test]
fn exact_balance_sixteen_output_spend_does_not_require_merge() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let friend = Keypair::new();
    let recipient = open_wallet(&friend, &backend);
    register_user(
        &backend,
        friend.pubkey(),
        &recipient.shielded_address(),
        false,
        true,
    );
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_600, 1, 1);

    let payments: Vec<_> = (0..16)
        .map(|_| Payment::Private {
            recipient: friend.pubkey(),
            amount: 100,
        })
        .collect();
    // Exact balance (1600 == 16 * 100) needs no change output -> fits 1x16 shape -> reaches prover.
    let err = wallet
        .prepare_spend(None, payments, None, None)
        .unwrap_err();
    assert_eq!(err, WalletError::ProofInvalid);

    // Non-exact balance across 16 private outputs requires a 17th change output -> TransactionTooLarge.
    let non_exact: Vec<_> = (0..16)
        .map(|_| Payment::Private {
            recipient: friend.pubkey(),
            amount: 99,
        })
        .collect();
    let err = wallet
        .prepare_spend(None, non_exact, None, None)
        .unwrap_err();
    assert_eq!(err, WalletError::TransactionTooLarge);
}

#[test]
fn max_spendable_includes_exact_balance_spends() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_600, 1, 1);
    assert_eq!(wallet.scan().unwrap().max_spendable(SOL_MINT, 16), 1_600);
}

#[test]
fn larger_unrelated_utxo_does_not_break_exact_spend() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let friend = Keypair::new();
    let recipient = open_wallet(&friend, &backend);
    register_user(
        &backend,
        friend.pubkey(),
        &recipient.shielded_address(),
        false,
        true,
    );
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_600, 1, 1);
    let payments: Vec<_> = (0..16)
        .map(|_| Payment::Private {
            recipient: friend.pubkey(),
            amount: 100,
        })
        .collect();
    let prepare = || {
        wallet
            .prepare_spend(None, payments.clone(), None, None)
            .unwrap_err()
    };
    assert_eq!(prepare(), WalletError::ProofInvalid);
    // Receiving a larger UTXO must not break the existing exact-match spend.
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 2_000, 2, 2);
    assert_eq!(prepare(), WalletError::ProofInvalid);
}

#[test]
fn scan_does_not_show_utxo_reserved_and_settled_during_read() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = Arc::new(open_wallet(&signer, &backend));
    let n = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 1);
    let entered = Arc::new(Barrier::new(2));
    let resume = Arc::new(Barrier::new(2));
    backend.state().pause_read = Some((Arc::clone(&entered), Arc::clone(&resume)));

    let reader = Arc::clone(&wallet);
    let thread = std::thread::spawn(move || reader.scan().unwrap());
    entered.wait();

    // Reserve, submit, and settle the UTXO entirely while the read is paused.
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![n],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pending.message_bytes());
    backend.state().slot = SLOT + 1;
    backend.state().encrypted_utxos.clear();
    backend
        .state()
        .indexed_by_sig
        .insert(sig, indexed_response(SLOT + 1, SLOT + 1, sig));
    let result = wallet.submit(pending.id(), &[sig]);
    resume.wait();

    assert!(result.unwrap().is_final());
    let scan = thread.join().unwrap();
    assert_eq!(wallet.scan().unwrap().spendable_utxos().len(), 0);
    assert_eq!(scan.spendable_utxos().len(), 0);
}

#[test]
fn exact_pair_survives_an_unrelated_deposit() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let friend = Keypair::new();
    let recipient = open_wallet(&friend, &backend);
    register_user(
        &backend,
        friend.pubkey(),
        &recipient.shielded_address(),
        false,
        true,
    );
    let payments: Vec<_> = (0..16)
        .map(|_| Payment::Private {
            recipient: friend.pubkey(),
            amount: 100,
        })
        .collect();
    let prepare = || {
        wallet
            .prepare_spend(None, payments.clone(), None, None)
            .unwrap_err()
    };
    for (i, amount) in [
        810, 790, 110, 120, 130, 140, 150, 160, 170, 180, 190, 200, 210, 220,
    ]
    .into_iter()
    .enumerate()
    {
        add_deposit_utxo(&backend, &wallet, Mint::SOL, amount, (i + 1) as u8, 1);
    }
    assert_eq!(prepare(), WalletError::ProofInvalid);
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 811, 15, 2);
    assert_eq!(prepare(), WalletError::ProofInvalid);
}

#[test]
fn exact_spend_distinguishes_reserved_funds_from_shortfall() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let friend = Keypair::new();
    let recipient = open_wallet(&friend, &backend);
    register_user(
        &backend,
        friend.pubkey(),
        &recipient.shielded_address(),
        false,
        true,
    );
    let payments: Vec<_> = (0..8)
        .map(|_| Payment::Private {
            recipient: friend.pubkey(),
            amount: 100,
        })
        .collect();
    let prepare = || {
        wallet
            .prepare_spend(None, payments.clone(), None, None)
            .unwrap_err()
    };
    let nullifiers: Vec<_> = (1..=10)
        .map(|seed| add_deposit_utxo(&backend, &wallet, Mint::SOL, 80, seed, 1))
        .collect();
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nullifiers[0]],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let held = prepare();
    wallet.cancel(pending.id()).unwrap();
    assert_eq!(prepare(), WalletError::ProofInvalid);
    assert_eq!(held, WalletError::UtxosReserved { amount: 800 });
}

#[test]
fn max_spendable_uses_compatible_trees_for_exact_spend() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let friend = Keypair::new();
    let recipient = open_wallet(&friend, &backend);
    register_user(
        &backend,
        friend.pubkey(),
        &recipient.shielded_address(),
        false,
        true,
    );
    for (seed, (amount, tree)) in [(800, 0), (700, 1), (600, 2), (500, 0)]
        .into_iter()
        .enumerate()
    {
        add_deposit_on_tree(
            &backend,
            &wallet,
            Mint::SOL,
            amount,
            (seed + 1) as u8,
            1,
            tree,
        );
    }
    let scan = wallet.scan().unwrap();
    let payments: Vec<_> = (0..16)
        .map(|_| Payment::Private {
            recipient: friend.pubkey(),
            amount: 125,
        })
        .collect();
    let err = wallet
        .prepare_spend(None, payments, None, None)
        .unwrap_err();
    assert_eq!(err, WalletError::ProofInvalid);
    assert_eq!(scan.max_spendable(SOL_MINT, 16), 2_000);
}

#[test]
fn multi_tree_spend_with_change_uses_the_same_pair_as_the_reported_limit() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let recipient = Keypair::new();
    let friend = open_wallet(&recipient, &backend);
    register_user(
        &backend,
        recipient.pubkey(),
        &friend.shielded_address(),
        false,
        true,
    );
    for (seed, (amount, tree)) in [(800, 0), (700, 1), (500, 0)].into_iter().enumerate() {
        add_deposit_on_tree(
            &backend,
            &wallet,
            Mint::SOL,
            amount,
            (seed + 1) as u8,
            1,
            tree,
        );
    }
    let prepare = |amount| {
        wallet
            .prepare_spend(
                None,
                vec![Payment::Private {
                    recipient: recipient.pubkey(),
                    amount,
                }],
                None,
                None,
            )
            .unwrap_err()
    };

    assert_eq!(prepare(1_950), WalletError::ProofInvalid);
    add_deposit_on_tree(&backend, &wallet, Mint::SOL, 600, 4, 2, 2);
    assert_eq!(wallet.scan().unwrap().max_spendable(SOL_MINT, 1), 2_000);
    assert_eq!(prepare(2_000), WalletError::ProofInvalid);
    assert_eq!(prepare(1_950), WalletError::ProofInvalid);
}

#[test]
fn reported_maximum_can_be_selected_by_the_transaction_crate() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    for (seed, (amount, tree)) in [(800, 0), (700, 1), (600, 2), (500, 0)]
        .into_iter()
        .enumerate()
    {
        add_deposit_on_tree(
            &backend,
            &wallet,
            Mint::SOL,
            amount,
            (seed + 1) as u8,
            1,
            tree,
        );
    }
    let scan = wallet.scan().unwrap();
    let empty = std::collections::HashSet::new();
    let maximum =
        spr_transaction::max_spendable_amount(scan.spendable.utxos(), SOL_MINT, &empty, 3);
    assert_eq!(maximum, 2_000);
    let inputs = spr_transaction::select_spend_with_limit(
        scan.spendable.utxos(),
        SOL_MINT,
        maximum,
        &empty,
        3,
    )
    .unwrap();
    assert_eq!(inputs.iter().map(|u| u.utxo.amount).sum::<u64>(), maximum);
}

#[test]
fn reported_maximum_survives_a_larger_input_on_a_third_tree() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let recipient = Keypair::new();
    let friend = open_wallet(&recipient, &backend);
    register_user(
        &backend,
        recipient.pubkey(),
        &friend.shielded_address(),
        false,
        true,
    );
    for seed in 1..=8 {
        let tree = if seed <= 4 { 1 } else { 2 };
        add_deposit_on_tree(&backend, &wallet, Mint::SOL, 800, seed, 1, tree);
    }
    for i in 0..10u8 {
        add_deposit_on_tree(
            &backend,
            &wallet,
            Mint::SOL,
            750 - 10 * u64::from(i),
            9 + i,
            1,
            1,
        );
    }
    let prepare_max = || {
        let max = wallet.scan().unwrap().max_spendable(SOL_MINT, 16);
        assert_eq!(max, 6_400);
        let payments = vec![
            Payment::Private {
                recipient: recipient.pubkey(),
                amount: max / 16,
            };
            16
        ];
        wallet
            .prepare_spend(None, payments, None, None)
            .unwrap_err()
    };
    assert_eq!(prepare_max(), WalletError::ProofInvalid);
    add_deposit_on_tree(&backend, &wallet, Mint::SOL, 801, 19, 2, 0);
    assert_eq!(prepare_max(), WalletError::ProofInvalid);
}

#[test]
fn wallet_scan_resumes_from_finalized_checkpoint() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    backend.state().slot = 20;
    backend.state().finalized_slot = Some(10);
    let wallet = open_wallet(&signer, &backend);
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);

    // First scan fetches full history (floor = None) and saves a finalized checkpoint at slot 10.
    let first = wallet.scan().unwrap();
    assert_eq!(first.balance(SOL_MINT), 1_000);
    assert!(backend.state().scan_floors.iter().all(Option::is_none));
    backend.state().scan_floors.clear();

    // Second scan resumes from slot 10 and still reports the finalized balance.
    backend.state().slot = 30;
    backend.state().finalized_slot = Some(25);
    let second = wallet.scan().unwrap();
    assert_eq!(second.balance(SOL_MINT), 1_000);
    assert!(!backend.state().scan_floors.is_empty());
    assert!(backend
        .state()
        .scan_floors
        .iter()
        .all(|floor| *floor == Some(10)));
    backend.state().scan_floors.clear();

    // A new deposit above slot 25 is picked up incrementally and advances the checkpoint.
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 500, 2, 28);
    backend.state().slot = 40;
    backend.state().finalized_slot = Some(35);
    let third = wallet.scan().unwrap();
    assert_eq!(third.balance(SOL_MINT), 1_500);
    assert!(backend
        .state()
        .scan_floors
        .iter()
        .all(|floor| *floor == Some(25)));
}

#[test]
fn an_exported_checkpoint_resumes_a_wallet_opened_later() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    backend.state().slot = 20;
    backend.state().finalized_slot = Some(10);
    let wallet = open_wallet(&signer, &backend);
    let token = Mint::new(Pubkey::new_unique(), 2);
    register_spl_mint(&backend, token.asset, token.asset_id, true);
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    add_deposit_utxo(&backend, &wallet, token, 700, 2, 3);

    // A wallet that has not scanned has nothing to export.
    assert_eq!(wallet.export_checkpoint(), None);
    wallet.scan().unwrap();
    let exported = wallet.export_checkpoint().unwrap();
    assert_eq!(exported.through, 10);
    assert_eq!(exported.transactions, 2);
    assert!(exported.bytes.starts_with(b"SPRC\x02"));
    assert_eq!(wallet.export_checkpoint().unwrap(), exported);

    // Opened later without it, a wallet reads the whole history.
    backend.state().slot = 30;
    backend.state().finalized_slot = Some(25);
    add_deposit_utxo(&backend, &wallet, Mint::SOL, 500, 3, 22);
    let cold = open_wallet(&signer, &backend);
    backend.state().scan_floors.clear();
    assert_eq!(cold.scan().unwrap().balance(SOL_MINT), 1_500);
    assert!(backend.state().scan_floors.iter().all(Option::is_none));

    // Given the checkpoint, it reads only what came after it, and ends with
    // the same account: the earlier notes come from the checkpoint, the
    // token's name from the pool's listing, read again.
    let resumed = open_wallet(&signer, &backend);
    assert_eq!(resumed.restore_checkpoint(&exported.bytes), Ok(true));
    backend.state().scan_floors.clear();
    let scan = resumed.scan().unwrap();
    assert_eq!(scan.balance(SOL_MINT), 1_500);
    assert_eq!(scan.balance(token.asset), 700);
    assert_eq!(scan.activity().len(), 3);
    assert!(scan.unresolved_asset_ids().is_empty());
    let floors = backend.state().scan_floors.clone();
    assert!(!floors.is_empty());
    assert!(floors.iter().all(|floor| *floor == Some(10)), "{floors:?}");
    let moved_on = resumed.export_checkpoint().unwrap();
    assert_eq!((moved_on.through, moved_on.transactions), (25, 3));

    // A wallet keeps its own checkpoint over an older one it is handed.
    assert_eq!(resumed.restore_checkpoint(&exported.bytes), Ok(false));
    assert_eq!(resumed.export_checkpoint().unwrap(), moved_on);

    // Another wallet's checkpoint, another version's and damaged bytes are
    // refused, and leave the wallet to read the whole history.
    let other = open_wallet(&Keypair::new(), &backend);
    assert_eq!(
        other.restore_checkpoint(&exported.bytes),
        Err(WalletError::InvalidScanCheckpoint)
    );
    assert_eq!(other.export_checkpoint(), None);
    let fresh = open_wallet(&signer, &backend);
    let bytes = &exported.bytes;
    let mut another_version = bytes.clone();
    another_version[4] = 1;
    let mut not_a_checkpoint = bytes.clone();
    not_a_checkpoint[0] = b'X';
    let mut trailing = bytes.clone();
    trailing.push(0);
    for refused in [
        &bytes[..bytes.len() - 1],
        &another_version,
        &not_a_checkpoint,
        &trailing,
        &bytes[..4],
        &[],
    ] {
        assert_eq!(
            fresh.restore_checkpoint(refused),
            Err(WalletError::InvalidScanCheckpoint)
        );
    }
    assert_eq!(fresh.export_checkpoint(), None);
}

#[test]
fn exported_keys_reject_restoration_under_another_owner() {
    let signer = Keypair::new();
    let other = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let exported = wallet.export_keys();
    assert_eq!(exported.owner, signer.pubkey());

    // Importing under a different owner fails.
    let restored = Wallet::from_keys(other.pubkey(), exported.clone(), test_client(&backend));
    assert_eq!(restored.err(), Some(WalletError::InvalidWalletKeys));

    // Tampering the recorded owner also fails even when passing the original owner.
    let mut tampered = exported;
    tampered.owner = other.pubkey();
    let restored = Wallet::from_keys(signer.pubkey(), tampered, test_client(&backend));
    assert_eq!(restored.err(), Some(WalletError::InvalidWalletKeys));
}

#[test]
fn signature_reconcile_settles_matching_local_pending_entries() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let nf = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 1_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pending.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    assert!(matches!(
        wallet.submit(pending.id(), &[sig]).unwrap(),
        TransactionOutcome::Unknown { .. }
    ));
    assert!(wallet.state().reserved_nullifiers().contains(&nf));

    // Confirmed on-chain failure via ReconcileTarget::Signature settles the matching local entry.
    backend
        .state()
        .history_statuses
        .entry(sig)
        .or_default()
        .push_back(Ok(Some(confirmed_status(
            SLOT,
            Some(ChainError::AccountNotFound),
        ))));
    assert!(wallet
        .reconcile(ReconcileTarget::Signature {
            signature: sig,
            last_valid_block_height: None,
            needs_indexing: true,
        })
        .is_err());
    let scan = wallet.scan().unwrap();
    assert_eq!(scan.balance(SOL_MINT), 1_000);
    assert_eq!(scan.max_spendable(SOL_MINT, 1), 1_000);

    // A locally tracked Spend keeps its reservation when confirmed-but-unindexed,
    // even if the caller passes needs_indexing = false, and settles once indexed.
    let pending2 = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 1_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig2 = signer.sign_message(&pending2.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    assert!(matches!(
        wallet.submit(pending2.id(), &[sig2]).unwrap(),
        TransactionOutcome::Unknown { .. }
    ));
    backend
        .state()
        .history_statuses
        .entry(sig2)
        .or_default()
        .push_back(Ok(Some(confirmed_status(SLOT, None))));
    assert_eq!(
        wallet
            .reconcile(ReconcileTarget::Signature {
                signature: sig2,
                last_valid_block_height: None,
                needs_indexing: false,
            })
            .unwrap(),
        TransactionOutcome::PendingIndexing {
            signature: sig2,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().contains(&nf));

    backend
        .state()
        .indexed_by_sig
        .insert(sig2, indexed_response(SLOT, SLOT, sig2));
    assert_eq!(
        wallet
            .reconcile(ReconcileTarget::Signature {
                signature: sig2,
                last_valid_block_height: None,
                needs_indexing: false,
            })
            .unwrap(),
        TransactionOutcome::Indexed {
            signature: sig2,
            slot: SLOT,
        }
    );
    assert!(wallet.state().reserved_nullifiers().is_empty());
}

#[test]
fn scan_keeps_proofless_deposits_with_same_leaf_index_on_different_trees() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    backend.state().finalized_slot = Some(8);
    // Same seed produces the same tx signature and leaf index on two distinct trees.
    add_deposit_on_tree(&backend, &wallet, Mint::SOL, 1_000, 1, 2, 0);
    add_deposit_on_tree(&backend, &wallet, Mint::SOL, 500, 1, 2, 1);
    {
        let mut s = backend.state();
        let other = s.encrypted_utxos.pop().unwrap();
        assert_eq!(s.encrypted_utxos[0].signature, other.signature);
        s.encrypted_utxos[0].outputs.extend(other.outputs);
    }
    let full = wallet.scan().unwrap().balance(SOL_MINT);
    let resumed = wallet.scan().unwrap().balance(SOL_MINT);
    assert_eq!((full, resumed), (1_500, 1_500));
}

#[test]
fn deposit_and_merge_follow_current_output_tree_on_rollover() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    // Deposit before any scan queries the current output tree from the indexer.
    let before_scan = wallet
        .prepare_deposit(deposit_of(None, 1_000), None, None, None)
        .unwrap();
    assert!(before_scan
        .message()
        .static_account_keys()
        .contains(&pda::tree(TREE)));

    // After tree rollover, deposits immediately target the new output tree.
    backend.state().output_tree_id = Some(5);
    let after_rollover = wallet
        .prepare_deposit(deposit_of(None, 1_000), None, None, None)
        .unwrap();
    assert!(after_rollover
        .message()
        .static_account_keys()
        .contains(&pda::tree(5)));

    // Without an advertised output tree, deposits fall back to tree 0.
    backend.state().output_tree_id = None;
    let fallback = wallet
        .prepare_deposit(deposit_of(None, 1_000), None, None, None)
        .unwrap();
    assert!(fallback
        .message()
        .static_account_keys()
        .contains(&pda::tree(0)));

    // Merges spending inputs from tree 0 target the current output tree (5) rather than tree 0.
    backend.state().output_tree_id = Some(5);
    register_user(
        &backend,
        signer.pubkey(),
        &wallet.shielded_address(),
        true,
        true,
    );
    add_deposit_on_tree(&backend, &wallet, Mint::SOL, 1_000, 1, 2, 0);
    add_deposit_on_tree(&backend, &wallet, Mint::SOL, 2_000, 2, 3, 0);
    let captured_output_tree = Arc::new(Mutex::new(None));
    let capture = Arc::clone(&captured_output_tree);
    backend.state().prover_hook = Some(Arc::new(move |req| {
        if req.url.contains("/prove/") {
            let body: serde_json::Value = serde_json::from_slice(&req.body).unwrap();
            *capture.lock().unwrap() = body
                .get("output_tree_id")
                .or_else(|| body.get("outputTreeId"))
                .cloned();
        }
        Ok(invalid_proof_response(req))
    }));
    assert_eq!(
        wallet.prepare_merge(None, None, None, None).unwrap_err(),
        WalletError::ProofInvalid
    );
    let seen_tree = captured_output_tree
        .lock()
        .unwrap()
        .clone()
        .expect("prover saw output tree id");
    assert!(
        seen_tree == json!(5) || seen_tree == json!("5") || seen_tree == json!("0x5"),
        "expected merge output tree 5, got {seen_tree}"
    );
}

#[test]
fn outgoing_recipients_by_signature_matches_single_signature_lookup() {
    let signer = Keypair::new();
    let recipient_a = Keypair::new();
    let recipient_b = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let nf1 = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    let nf2 = add_deposit_utxo(&backend, &wallet, Mint::SOL, 2_000, 2, 3);

    let confidential_slot = |view_tag: [u8; 32], hash: [u8; 32]| OutputSlot {
        view_tag,
        output_context: OutputContext {
            hash,
            tree_id: TREE,
            leaf_index: 0,
        },
        payload: borsh::to_vec(&spr_event::OutputDataEncoding::Encrypted(vec![
            spr_transaction::serialization::scheme::EncryptedScheme::Confidential.as_byte(),
            0,
            1,
        ]))
        .unwrap(),
    };
    let sig1 = Signature::from([31; 64]);
    let sig2 = Signature::from([32; 64]);
    let self_tag = wallet
        .shielded_address()
        .signing_pubkey
        .confidential_view_tag()
        .unwrap();
    backend.state().nullifier_txs.push(TransactionEvents {
        signature: sig1,
        slot: 5,
        events: vec![ShieldedTransaction {
            tx_signature: sig1,
            slot: 5,
            event_index: Some(0),
            tx_viewing_pk: None,
            salt: None,
            proofless: false,
            ring_config: None,
            ring_program_id: None,
            nullifiers: vec![nf1],
            output_slots: vec![
                confidential_slot(recipient_a.pubkey().to_bytes(), [1; 32]),
                confidential_slot(self_tag, [2; 32]),
            ],
            messages: Vec::new(),
        }],
    });
    backend.state().nullifier_txs.push(TransactionEvents {
        signature: sig2,
        slot: 6,
        events: vec![ShieldedTransaction {
            tx_signature: sig2,
            slot: 6,
            event_index: Some(0),
            tx_viewing_pk: None,
            salt: None,
            proofless: false,
            ring_config: None,
            ring_program_id: None,
            nullifiers: vec![nf2],
            output_slots: vec![
                confidential_slot(recipient_b.pubkey().to_bytes(), [3; 32]),
                confidential_slot(recipient_a.pubkey().to_bytes(), [4; 32]),
            ],
            messages: Vec::new(),
        }],
    });

    let scan = wallet.scan().unwrap();
    let by_sig = scan.outgoing_recipients_by_signature();
    assert_eq!(by_sig.get(&sig1), Some(&scan.outgoing_recipients(sig1)));
    assert_eq!(by_sig.get(&sig2), Some(&scan.outgoing_recipients(sig2)));
    assert_eq!(by_sig[&sig1], vec![recipient_a.pubkey()]);
    let mut expected_two = vec![recipient_a.pubkey(), recipient_b.pubkey()];
    expected_two.sort();
    assert_eq!(by_sig[&sig2], expected_two);
}

#[test]
fn a_journal_keeps_a_sponsored_deposit_and_a_payment_to_a_shielded_address() {
    let signer = Keypair::new();
    let sponsor = Keypair::new();
    let depositor = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let nullifier = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);

    // Two assets from another account's funds, a sponsor paying: handed out
    // for the sponsor to sign and send.
    let token = Pubkey::new_unique();
    let deposit_operation = Operation::Deposit {
        depositor: depositor.pubkey(),
        deposits: vec![
            DepositAmount::new(None, 700),
            DepositAmount::new(Some(token), 250),
        ],
        created_spl_interfaces: vec![token],
    };
    let deposit = prepare_reserved_tx(
        &wallet,
        sponsor.pubkey(),
        Some(depositor.pubkey()),
        Vec::new(),
        deposit_operation.clone(),
        LAST_VALID_BLOCK_HEIGHT,
    );
    let deposit_signature = depositor.sign_message(&deposit.message_bytes());
    wallet
        .signed_transaction(deposit.id(), &[(depositor.pubkey(), deposit_signature)])
        .unwrap();

    // A spend that pays a shielded address beside an account.
    let address = open_wallet(&Keypair::new(), &backend).shielded_address();
    let spend_operation = Operation::Spend {
        mint: SOL_MINT,
        payments: vec![
            Payment::Shielded {
                recipient: address,
                amount: 400,
            },
            Payment::Private {
                recipient: Pubkey::new_unique(),
                amount: 100,
            },
        ],
        created_token_accounts: Vec::new(),
    };
    let spend = prepare_reserved_tx(
        &wallet,
        sponsor.pubkey(),
        Some(signer.pubkey()),
        vec![nullifier],
        spend_operation.clone(),
        LAST_VALID_BLOCK_HEIGHT,
    );
    let spend_signature = signer.sign_message(&spend.message_bytes());
    wallet
        .signed_transaction(spend.id(), &[(signer.pubkey(), spend_signature)])
        .unwrap();

    // Both come back as they were in a wallet opened later.
    let journal = wallet.export_pending();
    let reopened = open_wallet(&signer, &backend);
    assert_eq!(reopened.restore_pending(&journal).unwrap().len(), 2);
    let listed = reopened.pending_transactions();
    assert_eq!(
        listed
            .iter()
            .map(|pending| (&pending.operation, &pending.status))
            .collect::<Vec<_>>(),
        [
            (&deposit_operation, &PendingStatus::External),
            (&spend_operation, &PendingStatus::External),
        ]
    );
    assert!(listed[0].reserved_nullifiers.is_empty());
    assert_eq!(listed[1].reserved_nullifiers, [nullifier]);

    // A journal that changed where it was kept is refused, whichever bit
    // changed, and restores nothing.
    let fresh = open_wallet(&signer, &backend);
    for at in 0..journal.len() {
        for bit in 0..8 {
            let mut changed = journal.clone();
            changed[at] ^= 1 << bit;
            assert_eq!(
                fresh.restore_pending(&changed),
                Err(WalletError::InvalidPendingJournal),
                "byte {at} bit {bit}"
            );
        }
    }
    assert!(fresh.pending_transactions().is_empty());
    assert_eq!(fresh.restore_pending(&journal).unwrap().len(), 2);
}

#[test]
fn pending_enumeration_and_journal_survive_process_restart() {
    let signer = Keypair::new();
    let sponsor = Keypair::new();
    let other = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    let nf_ext = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    let nf_sub = add_deposit_utxo(&backend, &wallet, Mint::SOL, 2_000, 2, 3);
    let nf_conf = add_deposit_utxo(&backend, &wallet, Mint::SOL, 3_000, 3, 4);

    // 1) External (sponsored) spend: owner signs, sponsor has not signed yet.
    let ext = prepare_reserved_tx(
        &wallet,
        sponsor.pubkey(),
        Some(signer.pubkey()),
        vec![nf_ext],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 1_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let owner_ext_sig = signer.sign_message(&ext.message_bytes());
    wallet
        .signed_transaction(ext.id(), &[(signer.pubkey(), owner_ext_sig)])
        .unwrap();

    // 2) Submitted spend in Unknown state.
    let sub = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf_sub],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 2_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sub_sig = signer.sign_message(&sub.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    assert!(matches!(
        wallet.submit(sub.id(), &[sub_sig]).unwrap(),
        TransactionOutcome::Unknown { .. }
    ));

    // 3) Confirmed spend awaiting indexing.
    let conf = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf_conf],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 3_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let conf_sig = signer.sign_message(&conf.message_bytes());
    assert_eq!(
        wallet.submit(conf.id(), &[conf_sig]).unwrap(),
        TransactionOutcome::PendingIndexing {
            signature: conf_sig,
            slot: SLOT,
        }
    );

    // 4) Prepared (unsent) deposit appears in live enumeration, but is omitted from the durable journal.
    let dep = wallet
        .prepare_deposit(deposit_of(None, 500), None, None, None)
        .unwrap();

    let listed = wallet.pending_transactions();
    assert_eq!(listed.len(), 4);
    assert_eq!(listed[0].id, ext.id());
    assert_eq!(listed[0].status, PendingStatus::External);
    assert_eq!(listed[0].reserved_nullifiers, vec![nf_ext]);
    assert_eq!(listed[1].id, sub.id());
    assert_eq!(
        listed[1].status,
        PendingStatus::Submitted { signature: sub_sig }
    );
    assert_eq!(listed[2].id, conf.id());
    assert_eq!(
        listed[2].status,
        PendingStatus::Confirmed {
            signature: conf_sig,
            slot: SLOT,
        }
    );
    assert_eq!(listed[3].id, dep.id());
    assert_eq!(listed[3].status, PendingStatus::Prepared);

    let journal = wallet.export_pending();
    let ext_msg = ext.message_bytes();
    drop(wallet);

    // Another owner's wallet refuses the journal.
    let other_wallet = open_wallet(&other, &backend);
    assert_eq!(
        other_wallet.restore_pending(&journal),
        Err(WalletError::InvalidPendingJournal)
    );
    assert!(other_wallet.pending_transactions().is_empty());

    // Simulate restart: open a fresh Wallet for the original owner and restore.
    let restored_wallet = open_wallet(&signer, &backend);
    assert_eq!(
        restored_wallet.scan().unwrap().max_spendable(SOL_MINT, 1),
        6_000
    );

    // Bad header, version, truncation, and trailing bytes fail without mutating state.
    let mut bad_version = journal.clone();
    bad_version[4] = 99;
    assert_eq!(
        restored_wallet.restore_pending(&bad_version),
        Err(WalletError::InvalidPendingJournal)
    );
    let mut with_trailing = journal.clone();
    with_trailing.push(0);
    assert_eq!(
        restored_wallet.restore_pending(&with_trailing),
        Err(WalletError::InvalidPendingJournal)
    );
    assert_eq!(
        restored_wallet.restore_pending(&journal[..journal.len() - 1]),
        Err(WalletError::InvalidPendingJournal)
    );
    assert!(restored_wallet.pending_transactions().is_empty());

    // Unsent Prepared deposit was omitted, so only the 3 post-prepare entries restore.
    let restored_ids = restored_wallet.restore_pending(&journal).unwrap();
    assert_eq!(restored_ids.len(), 3);
    assert_eq!(
        restored_wallet.scan().unwrap().max_spendable(SOL_MINT, 1),
        0
    );

    // Re-importing the same journal fails cleanly (overlapping reservations/signatures).
    assert_eq!(
        restored_wallet.restore_pending(&journal),
        Err(WalletError::InvalidPendingJournal)
    );

    // Restored External spend verifies the sponsor's signature and settles once indexed.
    let sponsor_sig = sponsor.sign_message(&ext_msg);
    backend
        .state()
        .history_statuses
        .entry(sponsor_sig)
        .or_default()
        .push_back(Ok(Some(confirmed_status(SLOT, None))));
    backend
        .state()
        .indexed_by_sig
        .insert(sponsor_sig, indexed_response(SLOT, SLOT, sponsor_sig));
    assert_eq!(
        restored_wallet
            .reconcile(ReconcileTarget::External {
                id: restored_ids[0],
                signature: sponsor_sig,
            })
            .unwrap(),
        TransactionOutcome::Indexed {
            signature: sponsor_sig,
            slot: SLOT,
        }
    );
    assert!(!restored_wallet
        .state()
        .reserved_nullifiers()
        .contains(&nf_ext));

    // Restored Confirmed spend settles once the indexer catches up.
    backend
        .state()
        .indexed_by_sig
        .insert(conf_sig, indexed_response(SLOT, SLOT, conf_sig));
    assert_eq!(
        restored_wallet.reconcile(restored_ids[2]).unwrap(),
        TransactionOutcome::Indexed {
            signature: conf_sig,
            slot: SLOT,
        }
    );
    assert!(!restored_wallet
        .state()
        .reserved_nullifiers()
        .contains(&nf_conf));

    // Only the Submitted spend remains.
    let remaining = restored_wallet.pending_transactions();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, restored_ids[1]);
}

#[test]
fn abandon_reads_the_fate_of_a_handed_out_transaction_from_the_chain() {
    let signer = Keypair::new();
    let sponsor = Keypair::new();
    let depositor = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let expired = LAST_VALID_BLOCK_HEIGHT + 1;
    // A deposit of another account's funds with a sponsor paying, signed by
    // the depositor and handed out: the sponsor's signature is its id.
    let hand_out_deposit = |wallet: &TestWallet, amount: u64| {
        let pending = wallet
            .prepare_deposit(
                deposit_of(None, amount),
                Some(depositor.pubkey()),
                Some(sponsor.pubkey()),
                None,
            )
            .unwrap();
        let signature = depositor.sign_message(&pending.message_bytes());
        wallet
            .signed_transaction(pending.id(), &[(depositor.pubkey(), signature)])
            .unwrap();
        pending
    };

    // 1) A deposit the sponsor never sent. Nothing is asked of the chain
    // while it can still land; once it cannot, it is looked for among the
    // depositor's transactions, on a node held to the slot read then, and it
    // is not there.
    let unsent = hand_out_deposit(&wallet, 500);
    backend.state().block_height = LAST_VALID_BLOCK_HEIGHT;
    assert!(matches!(
        wallet.abandon(unsent.id()),
        Err(WalletError::PendingNotExpired { .. })
    ));
    assert!(backend.state().history_required.is_empty());
    backend.state().block_height = expired;
    assert_eq!(wallet.abandon(unsent.id()), Ok(None));
    assert_eq!(backend.state().history_required, [Some(SLOT)]);
    assert!(wallet.pending_transactions().is_empty());

    // 2) A deposit the sponsor sent, whose answer never came back. Beside it
    // in the depositor's history: a transaction from before this one was
    // prepared, and another one after.
    backend.state().block_height = 1;
    let sent = hand_out_deposit(&wallet, 700);
    hand_out_deposit(&wallet, 701);
    let unrelated = wallet
        .prepare_deposit(deposit_of(None, 702), Some(depositor.pubkey()), None, None)
        .unwrap();
    wallet.cancel(unrelated.id()).unwrap();
    let other_message = unrelated.message().clone();
    let (earlier, later, landed_as) = (
        Signature::from([1; 64]),
        Signature::from([2; 64]),
        Signature::from([3; 64]),
    );
    land(
        &backend,
        depositor.pubkey(),
        earlier,
        SLOT - 1,
        sent.message(),
        false,
    );
    land(
        &backend,
        depositor.pubkey(),
        landed_as,
        SLOT + 2,
        sent.message(),
        false,
    );
    land(
        &backend,
        depositor.pubkey(),
        later,
        SLOT + 3,
        &other_message,
        false,
    );
    backend.state().slot = SLOT + 5;
    backend.state().block_height = expired;
    backend.state().message_reads.clear();

    // The journal carries what the search needs: a wallet opened later finds
    // the transaction as well.
    let reopened = open_wallet(&signer, &backend);
    let restored = reopened.restore_pending(&wallet.export_pending()).unwrap();
    assert_eq!(restored.len(), 2);
    assert_eq!(
        reopened.abandon(restored[0]),
        Ok(Some(TransactionOutcome::PendingIndexing {
            signature: landed_as,
            slot: SLOT + 2,
        }))
    );
    // Read oldest first and only from the slot it was prepared at: the
    // earlier transaction is not asked for, and the later one is not reached.
    assert_eq!(backend.state().message_reads, [landed_as]);
    // It is now a confirmed transaction like any other, settled once indexed.
    assert_eq!(
        reopened.pending_transactions()[0].status,
        PendingStatus::Confirmed {
            signature: landed_as,
            slot: SLOT + 2,
        }
    );
    backend
        .state()
        .indexed_by_sig
        .insert(landed_as, indexed_response(SLOT + 5, SLOT + 2, landed_as));
    assert_eq!(
        reopened.reconcile(restored[0]),
        Ok(TransactionOutcome::Indexed {
            signature: landed_as,
            slot: SLOT + 2,
        })
    );
    // The second deposit, which nobody sent, is told apart from the first.
    assert_eq!(reopened.abandon(restored[1]), Ok(None));
    assert!(reopened.pending_transactions().is_empty());

    // 3) A node that lags behind the slot read at expiry is not believed: the
    // call fails and the transaction is kept, until a node that has reached
    // it answers.
    backend.state().history_node_slot = Some(SLOT + 4);
    assert!(matches!(
        wallet.abandon(sent.id()),
        Err(WalletError::Client { .. })
    ));
    assert_eq!(wallet.pending_transactions().len(), 2);
    backend.state().history_node_slot = None;

    // A transaction the RPC lists and cannot serve is no answer either.
    let unreadable = Signature::from([4; 64]);
    backend
        .state()
        .address_history
        .entry(depositor.pubkey())
        .or_default()
        .push(AddressSignature {
            signature: unreadable,
            slot: SLOT,
            failed: false,
        });
    assert!(matches!(
        wallet.abandon(sent.id()),
        Err(WalletError::Client { .. })
    ));
    assert_eq!(wallet.pending_transactions().len(), 2);
    backend
        .state()
        .address_history
        .get_mut(&depositor.pubkey())
        .unwrap()
        .pop();
    assert!(matches!(
        wallet.abandon(sent.id()),
        Ok(Some(TransactionOutcome::Indexed { signature, .. })) if signature == landed_as
    ));

    // 4) A registration reserves nothing and is no pool transaction: found,
    // it is confirmed and done.
    let stranger = Keypair::new();
    let registering = open_wallet(&stranger, &backend);
    backend.state().block_height = 1;
    let registration = registering
        .prepare_registration(true, Some(sponsor.pubkey()), None)
        .unwrap()
        .unwrap();
    let signature = stranger.sign_message(&registration.message_bytes());
    registering
        .signed_transaction(registration.id(), &[(stranger.pubkey(), signature)])
        .unwrap();
    let registered_as = Signature::from([5; 64]);
    land(
        &backend,
        stranger.pubkey(),
        registered_as,
        SLOT + 6,
        registration.message(),
        false,
    );
    backend.state().slot = SLOT + 7;
    backend.state().block_height = expired;
    assert_eq!(
        registering.abandon(registration.id()),
        Ok(Some(TransactionOutcome::Confirmed {
            signature: registered_as,
            slot: SLOT + 6,
        }))
    );
    assert!(registering.pending_transactions().is_empty());

    // 5) A merging opt-in that was included and failed changed nothing.
    register_user(
        &backend,
        stranger.pubkey(),
        &registering.shielded_address(),
        false,
        true,
    );
    backend.state().block_height = 1;
    let opt_in = registering
        .prepare_merging(true, Some(sponsor.pubkey()), None)
        .unwrap()
        .unwrap();
    let signature = stranger.sign_message(&opt_in.message_bytes());
    registering
        .signed_transaction(opt_in.id(), &[(stranger.pubkey(), signature)])
        .unwrap();
    land(
        &backend,
        stranger.pubkey(),
        Signature::from([6; 64]),
        SLOT + 8,
        opt_in.message(),
        true,
    );
    backend.state().slot = SLOT + 9;
    backend.state().block_height = expired;
    assert_eq!(registering.abandon(opt_in.id()), Ok(None));
    assert!(registering.pending_transactions().is_empty());
}

#[test]
fn a_handed_out_transaction_is_found_past_the_first_page_of_a_busy_address() {
    let signer = Keypair::new();
    let sponsor = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let pending = wallet
        .prepare_deposit(deposit_of(None, 900), None, Some(sponsor.pubkey()), None)
        .unwrap();
    let signature = signer.sign_message(&pending.message_bytes());
    wallet
        .signed_transaction(pending.id(), &[(signer.pubkey(), signature)])
        .unwrap();

    // The account made 1,499 other transactions since, and many before.
    let other = wallet
        .prepare_deposit(deposit_of(None, 901), None, Some(sponsor.pubkey()), None)
        .unwrap();
    let numbered = |n: u32| {
        let mut bytes = [9u8; 64];
        bytes[..4].copy_from_slice(&n.to_le_bytes());
        Signature::from(bytes)
    };
    for n in 0..300 {
        land(
            &backend,
            signer.pubkey(),
            numbered(n),
            SLOT - 1,
            other.message(),
            false,
        );
    }
    let landed_as = Signature::from([8; 64]);
    land(
        &backend,
        signer.pubkey(),
        landed_as,
        SLOT + 1,
        pending.message(),
        false,
    );
    for n in 300..1_799 {
        land(
            &backend,
            signer.pubkey(),
            numbered(n),
            SLOT + 2,
            other.message(),
            false,
        );
    }
    backend.state().slot = SLOT + 3;
    backend.state().block_height = LAST_VALID_BLOCK_HEIGHT + 1;

    assert!(matches!(
        wallet.abandon(pending.id()),
        Ok(Some(TransactionOutcome::PendingIndexing { signature, .. })) if signature == landed_as
    ));
    // Two pages were listed, the second reaching below the slot it was
    // prepared at, and its message was the first one read.
    assert_eq!(backend.state().history_required.len(), 2);
    assert_eq!(backend.state().message_reads, [landed_as]);
}

#[test]
fn abandon_enforces_expiry_checks_chain_and_handles_external_and_submitted() {
    let signer = Keypair::new();
    let sponsor = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);

    // 1) Prepared entry cannot be abandoned (must use cancel).
    let dep = wallet
        .prepare_deposit(deposit_of(None, 500), None, None, None)
        .unwrap();
    assert!(matches!(
        wallet.abandon(dep.id()),
        Err(WalletError::InvalidPendingState(_))
    ));
    wallet.cancel(dep.id()).unwrap();

    // 2) External spend whose sponsor disappeared.
    let nf_ext = add_deposit_utxo(&backend, &wallet, Mint::SOL, 1_000, 1, 2);
    let ext = prepare_reserved_tx(
        &wallet,
        sponsor.pubkey(),
        Some(signer.pubkey()),
        vec![nf_ext],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 1_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let owner_sig = signer.sign_message(&ext.message_bytes());
    wallet
        .signed_transaction(ext.id(), &[(signer.pubkey(), owner_sig)])
        .unwrap();

    // Refused before blockhash expiry.
    backend.state().block_height = LAST_VALID_BLOCK_HEIGHT;
    assert_eq!(
        wallet.abandon(ext.id()),
        Err(WalletError::PendingNotExpired {
            current_height: LAST_VALID_BLOCK_HEIGHT,
            last_valid_block_height: LAST_VALID_BLOCK_HEIGHT,
        })
    );
    assert!(wallet.state().reserved_nullifiers().contains(&nf_ext));

    // Once expired and unspent on the caught-up indexer, releases reservation.
    backend.state().block_height = LAST_VALID_BLOCK_HEIGHT + 1;
    assert_eq!(wallet.abandon(ext.id()).unwrap(), None);
    assert!(!wallet.state().reserved_nullifiers().contains(&nf_ext));
    assert_eq!(wallet.scan().unwrap().max_spendable(SOL_MINT, 1), 1_000);

    // 3) External spend where the sponsor actually broadcast and landed silently.
    let ext_landed = prepare_reserved_tx(
        &wallet,
        sponsor.pubkey(),
        Some(signer.pubkey()),
        vec![nf_ext],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 1_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let owner_sig2 = signer.sign_message(&ext_landed.message_bytes());
    wallet
        .signed_transaction(ext_landed.id(), &[(signer.pubkey(), owner_sig2)])
        .unwrap();
    let silent_sig = Signature::from([44; 64]);
    backend.state().nullifier_txs.push(TransactionEvents {
        signature: silent_sig,
        slot: SLOT,
        events: vec![ShieldedTransaction {
            tx_signature: silent_sig,
            slot: SLOT,
            event_index: Some(0),
            tx_viewing_pk: None,
            salt: None,
            proofless: false,
            ring_config: None,
            ring_program_id: None,
            nullifiers: vec![nf_ext],
            output_slots: vec![],
            messages: vec![],
        }],
    });
    assert_eq!(
        wallet.abandon(ext_landed.id()).unwrap(),
        Some(TransactionOutcome::Indexed {
            signature: silent_sig,
            slot: SLOT,
        })
    );
    assert!(wallet.pending_transactions().is_empty());

    // 4) Submitted (Unknown) spend: refused on processed-only or RPC error, released once absent past expiry.
    let nf_sub = add_deposit_utxo(&backend, &wallet, Mint::SOL, 2_000, 2, 3);
    let sub = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf_sub],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 2_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sub_sig = signer.sign_message(&sub.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    assert!(matches!(
        wallet.submit(sub.id(), &[sub_sig]).unwrap(),
        TransactionOutcome::Unknown { .. }
    ));

    // Processed-only status refuses abandonment even past last_valid_block_height.
    backend
        .state()
        .history_statuses
        .insert(sub_sig, VecDeque::from([Ok(Some(processed_status(SLOT)))]));
    assert!(matches!(
        wallet.abandon(sub.id()),
        Err(WalletError::InvalidPendingState(_))
    ));
    assert!(wallet.state().reserved_nullifiers().contains(&nf_sub));

    // RPC error propagates and keeps reservation intact.
    backend
        .state()
        .history_statuses
        .insert(sub_sig, VecDeque::from([Err("rpc unavailable".into())]));
    assert!(matches!(
        wallet.abandon(sub.id()),
        Err(WalletError::Client { .. })
    ));
    assert!(wallet.state().reserved_nullifiers().contains(&nf_sub));

    // Absent in RPC history before expiry -> PendingTransactionNotExpired.
    backend.state().history_statuses.remove(&sub_sig);
    backend.state().block_height = LAST_VALID_BLOCK_HEIGHT;
    assert_eq!(
        wallet.abandon(sub.id()),
        Err(WalletError::PendingNotExpired {
            current_height: LAST_VALID_BLOCK_HEIGHT,
            last_valid_block_height: LAST_VALID_BLOCK_HEIGHT,
        })
    );

    // Absent in RPC history and unspent on indexer after expiry -> released (Ok(None)).
    backend.state().block_height = LAST_VALID_BLOCK_HEIGHT + 1;
    assert_eq!(wallet.abandon(sub.id()).unwrap(), None);
    assert!(!wallet.state().reserved_nullifiers().contains(&nf_sub));

    // 5) Submitted spend that actually confirmed failed on chain -> released (Ok(None)).
    let sub_fail = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf_sub],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 2_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let fail_sig = signer.sign_message(&sub_fail.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    assert!(matches!(
        wallet.submit(sub_fail.id(), &[fail_sig]).unwrap(),
        TransactionOutcome::Unknown { .. }
    ));
    backend.state().block_height = 1;
    backend.state().history_statuses.insert(
        fail_sig,
        VecDeque::from([Ok(Some(confirmed_status(
            SLOT,
            Some(ChainError::AccountNotFound),
        )))]),
    );
    assert_eq!(wallet.abandon(sub_fail.id()).unwrap(), None);
    assert!(!wallet.state().reserved_nullifiers().contains(&nf_sub));

    // 6) Submitted spend that confirmed on chain but isn't indexed yet -> PendingIndexing, reservation kept,
    //    and subsequent abandon on Confirmed is refused.
    let sub_conf = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf_sub],
        Operation::Spend {
            mint: SOL_MINT,
            payments: vec![Payment::Public {
                recipient: Pubkey::new_unique(),
                amount: 2_000,
            }],
            created_token_accounts: vec![],
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let conf_sig = signer.sign_message(&sub_conf.message_bytes());
    backend
        .state()
        .send_results
        .push_back(SendBehavior::Err(ClientError::Rpc("timeout".into())));
    assert!(matches!(
        wallet.submit(sub_conf.id(), &[conf_sig]).unwrap(),
        TransactionOutcome::Unknown { .. }
    ));
    backend.state().history_statuses.insert(
        conf_sig,
        VecDeque::from([Ok(Some(confirmed_status(SLOT, None)))]),
    );
    assert_eq!(
        wallet.abandon(sub_conf.id()).unwrap(),
        Some(TransactionOutcome::PendingIndexing {
            signature: conf_sig,
            slot: SLOT,
        })
    );
    assert!(wallet.state().reserved_nullifiers().contains(&nf_sub));
    assert!(matches!(
        wallet.abandon(sub_conf.id()),
        Err(WalletError::InvalidPendingState(_))
    ));
}

#[test]
fn export_pending_snapshots_in_flight_submitting_as_submitted() {
    let signer = Keypair::new();
    let backend = MockBackend::new();
    let wallet = open_wallet(&signer, &backend);
    let nf = [0x99; 32];
    let pending = prepare_reserved_tx(
        &wallet,
        signer.pubkey(),
        None,
        vec![nf],
        Operation::Merge {
            mint: SOL_MINT,
            amount: 500,
        },
        LAST_VALID_BLOCK_HEIGHT,
    );
    let sig = signer.sign_message(&pending.message_bytes());
    wallet.state().pending.get_mut(&pending.id()).unwrap().state =
        PendingState::Submitting { signature: sig };

    // Exporting mid-broadcast captures the signature so restart recovery can reconcile it.
    let journal = wallet.export_pending();
    let reopened = open_wallet(&signer, &backend);
    reopened.restore_pending(&journal).unwrap();
    let restored = reopened.pending_transactions();
    assert_eq!(restored.len(), 1);
    assert_eq!(
        restored[0].status,
        PendingStatus::Submitted { signature: sig }
    );
    assert_eq!(restored[0].reserved_nullifiers, vec![nf]);

    // Abandon is refused while Submitting is actively in flight.
    assert!(matches!(
        wallet.abandon(pending.id()),
        Err(WalletError::InvalidPendingState(_))
    ));
}
