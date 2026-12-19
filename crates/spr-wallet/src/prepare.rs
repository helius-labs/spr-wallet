use std::{
    collections::{HashMap, HashSet},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use solana_hash::Hash;
use solana_instruction::Instruction;
use solana_message::{v1, VersionedMessage};
use solana_pubkey::Pubkey;
use spr_client::{
    assemble, transaction_size,
    user_registry::{
        build_registration_transaction_sync, check_shielded_address,
        fetch_user_record_optional_checked, resolved_address_from_record,
        set_merge_encryption_instruction, RegisteredAddress,
    },
    BlockingIndexer, BlockingRpc, ClientError, ComputeBudgetConfig, DepositEntry, DepositRequest,
    DepositSource, HistoryFilters, InstructionProof, MergeSubmission, MerkleContext, MerkleProof,
    NonInclusionProof, Rpc, SignedPrivateTransaction, SpendProof, Submission, TransactionSize,
    UnsignedMessage, MERGE_CU_LIMIT, NULLIFIER_TREE_HEIGHT, STATE_TREE_HEIGHT,
};
use spr_instruction::instruction::{CreateAssociatedTokenAccount, DepositBuildError, Transact};
use spr_interface::{
    instruction::{instruction_data::transact::TransactProof, MAX_DEPOSIT_ASSETS},
    pda,
    state::ProtocolConfig,
    MAX_INPUT_TREES, PROGRAM_ID_PUBKEY,
};
use spr_keypair::ShieldedAddress;
use spr_transaction::{
    instructions::{
        merge::{MergeTransaction, MAX_MERGE_INPUTS, MERGE_DEFAULT_INPUT_COUNT},
        transact::ConfidentialTransaction,
    },
    is_spend_eligible, max_spend_inputs_for_outputs, select_merge, select_spend_with_limit,
    utxo::SppProofInputUtxo,
    TransactionError, WalletUtxo, SOL_MINT,
};
use spr_user_registry_interface::{user_record_pda, MergeEncryptionScheme, UserRecord};

use crate::{
    error::WalletError,
    pending::{DepositAmount, Operation, Payment, PreparedTransaction, PreparingGuard},
    wallet::Wallet,
};

const CREATE_TOKEN_ACCOUNT_UNITS: u32 = 40_000;
const MAX_COMPUTE_UNIT_LIMIT: u32 = 1_400_000;
const MERGE_LIFETIME: Duration = Duration::from_secs(10 * 60);

/// The pool's instructions of a deposit into this wallet's private balance,
/// for a caller that puts them in a transaction of its own: a multisig or a
/// program that signs for the depositor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositInstructions {
    /// The creation of each interface in `created_spl_interfaces`, then the
    /// one `deposit`. The depositor signs every one.
    pub instructions: Vec<Instruction>,
    pub depositor: Pubkey,
    /// One entry per asset, in the order asked for.
    pub deposits: Vec<DepositAmount>,
    /// The mints the pool had not registered: the depositor creates their
    /// interface, and pays its rent.
    pub created_spl_interfaces: Vec<Pubkey>,
}

/// A deposit as the wallet settled it, for the SDK's builder to build.
struct DepositPlan {
    depositor: Pubkey,
    tree: Pubkey,
    entries: Vec<DepositEntry>,
    deposits: Vec<DepositAmount>,
    created_spl_interfaces: Vec<Pubkey>,
}

impl DepositPlan {
    fn request<'a>(&'a self, recipient: &'a ShieldedAddress) -> DepositRequest<'a> {
        DepositRequest {
            recipient,
            depositor: self.depositor,
            tree: self.tree,
            entries: &self.entries,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistrationStatus {
    NotRegistered,
    Registered { merging_enabled: bool },
    Conflict,
}

impl<R: BlockingRpc, I: BlockingIndexer> Wallet<R, I> {
    pub fn registration_status(&self) -> Result<RegistrationStatus, WalletError> {
        let Some(record) = fetch_user_record_optional_checked(&self.client, self.owner)? else {
            return Ok(RegistrationStatus::NotRegistered);
        };
        let matches = resolved_address_from_record(self.owner, &record)
            .is_ok_and(|resolved| resolved.address == *self.keys.shielded_address());
        Ok(if matches {
            RegistrationStatus::Registered {
                merging_enabled: is_merging_enabled(&record),
            }
        } else {
            RegistrationStatus::Conflict
        })
    }

    /// What the user registry says of a shielded address the caller was
    /// handed, before paying it with [`Payment::Shielded`]: its account has
    /// no record, the record publishes these keys, or it publishes others,
    /// with the address it publishes now.
    ///
    /// A spend does not run this. It is the caller's check to run and to act
    /// on: an address that was replaced is stale or damaged, and a payment to
    /// it may be lost.
    ///
    /// The answer is the RPC's record, and the caught-up indexer must hold
    /// the same keys, as for a payment by account: one server alone cannot
    /// name the address a caller is told to use.
    pub fn check_shielded_address(
        &self,
        address: &ShieldedAddress,
    ) -> Result<RegisteredAddress, WalletError> {
        let status = check_shielded_address(&self.client, address)?;
        let published = match status {
            RegisteredAddress::NotRegistered => None,
            RegisteredAddress::Current => Some(*address),
            RegisteredAddress::Replaced { current } => Some(current),
        };
        let owner = address.solana_address()?;
        let indexed = self
            .client
            .get_user_records(vec![owner], Some(self.caught_up()?))?
            .records;
        let [indexed] = indexed.as_slice() else {
            return Err(ClientError::Rpc("inconsistent user records response".into()).into());
        };
        let agrees = match (published, indexed) {
            (None, None) => true,
            (Some(published), Some(indexed)) => {
                indexed.nullifier_pubkey == published.nullifier_pubkey
                    && indexed.viewing_pubkey == *published.viewing_pubkey.as_bytes()
            }
            _ => false,
        };
        if !agrees {
            return Err(WalletError::RecipientKeysMismatch { recipient: owner });
        }
        Ok(status)
    }

    pub fn prepare_registration(
        &self,
        enable_merging: bool,
        fee_payer: Option<Pubkey>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<Option<PreparedTransaction>, WalletError> {
        let Some(unsigned) = build_registration_transaction_sync(
            &self.client,
            self.owner,
            self.keys.shielded_address(),
            fee_payer,
        )
        .map_err(|err| match err {
            ClientError::UserRegistryKeysMismatch { owner } => {
                WalletError::RegistrationConflict { owner }
            }
            other => other.into(),
        })?
        else {
            return Ok(None);
        };
        let extra = enable_merging.then(|| {
            set_merge_encryption_instruction(self.owner, MergeEncryptionScheme::PoseidonCtrV1)
        });
        let budget = with_priority_fee(
            ComputeBudgetConfig::for_instruction_count(
                unsigned.instructions.len() + usize::from(extra.is_some()),
            ),
            self.effective_priority_fee(priority_fee_lamports),
        );
        let unsigned = recompile_message(
            unsigned,
            fee_payer.unwrap_or(self.owner),
            Vec::new(),
            extra.into_iter().collect(),
            budget,
        )?;
        let prepared_slot = self.client.get_slot()?;
        Ok(Some(self.state().insert_prepared(
            self.id,
            Operation::Registration { enable_merging },
            unsigned,
            prepared_slot,
        )))
    }

    /// Prepare the owner's opt in to (or out of) merges, with `fee_payer`
    /// paying the fee, or the owner when `None`. The owner signs either way:
    /// the record is its own.
    pub fn prepare_merging(
        &self,
        enabled: bool,
        fee_payer: Option<Pubkey>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<Option<PreparedTransaction>, WalletError> {
        let Some(record) = fetch_user_record_optional_checked(&self.client, self.owner)? else {
            return if enabled {
                Err(ClientError::UserRegistryRecordNotFound {
                    owner: self.owner,
                    record: user_record_pda(&self.owner).0,
                }
                .into())
            } else {
                Ok(None)
            };
        };
        if is_merging_enabled(&record) == enabled {
            return Ok(None);
        }
        let scheme = if enabled {
            MergeEncryptionScheme::PoseidonCtrV1
        } else {
            MergeEncryptionScheme::Disabled
        };
        let instruction = set_merge_encryption_instruction(self.owner, scheme);
        let blockhash = self.client.get_latest_blockhash()?;
        let budget = with_priority_fee(
            ComputeBudgetConfig::for_instruction_count(1),
            self.effective_priority_fee(priority_fee_lamports),
        );
        let payer = fee_payer.unwrap_or(self.owner);
        let unsigned = UnsignedMessage::compile(&payer, vec![instruction], blockhash, budget)?;
        let prepared_slot = self.client.get_slot()?;
        Ok(Some(self.state().insert_prepared(
            self.id,
            Operation::Merging { enabled },
            unsigned,
            prepared_slot,
        )))
    }

    /// Prepare a deposit of `depositor`'s public funds into this wallet's
    /// private balance: one output per entry of `deposits`, of up to five
    /// different assets, each named once.
    ///
    /// `depositor` is the wallet's owner when `None`. Another account can
    /// deposit just as well: the pool credits the shielded address the
    /// deposit names, whoever pays. `fee_payer` is the depositor when `None`.
    /// The depositor and the fee payer sign; the owner signs only as one of
    /// them.
    ///
    /// A mint the pool has not registered gets its interface created first,
    /// by the depositor, where the protocol lets it.
    ///
    /// The message is the SDK's ([`SprClient::deposit_message`](spr_client::SprClient::deposit_message)):
    /// its compute ceiling grows with the outputs, and a deposit too large
    /// for a transaction is refused before a blockhash is read.
    pub fn prepare_deposit(
        &self,
        deposits: Vec<DepositAmount>,
        depositor: Option<Pubkey>,
        fee_payer: Option<Pubkey>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<PreparedTransaction, WalletError> {
        let plan = self.plan_deposit(deposits, depositor)?;
        let payer = fee_payer.unwrap_or(plan.depositor);
        let unsigned = self
            .client
            .deposit_message(&plan.request(self.keys.shielded_address()), payer)?;
        let budget = with_priority_fee(unsigned.compute_budget, priority_fee_lamports);
        let unsigned = recompile_message(unsigned, payer, Vec::new(), Vec::new(), budget)?;
        let prepared_slot = self.client.get_slot()?;
        Ok(self.state().insert_prepared(
            self.id,
            Operation::Deposit {
                depositor: plan.depositor,
                deposits: plan.deposits,
                created_spl_interfaces: plan.created_spl_interfaces,
            },
            unsigned,
            prepared_slot,
        ))
    }

    /// The instructions [`Self::prepare_deposit`] compiles, and no message:
    /// for a depositor that cannot sign a transaction of its own, such as a
    /// multisig vault, whose caller wraps them.
    ///
    /// Nothing is kept of them: no pending entry, nothing reserved. A caller
    /// that sent them follows the transaction with
    /// [`ReconcileTarget::Signature`](crate::ReconcileTarget::Signature).
    pub fn deposit_instructions(
        &self,
        deposits: Vec<DepositAmount>,
        depositor: Option<Pubkey>,
    ) -> Result<DepositInstructions, WalletError> {
        let plan = self.plan_deposit(deposits, depositor)?;
        let instructions = plan.request(self.keys.shielded_address()).instructions()?;
        Ok(DepositInstructions {
            instructions,
            depositor: plan.depositor,
            deposits: plan.deposits,
            created_spl_interfaces: plan.created_spl_interfaces,
        })
    }

    /// What the wallet decides of a deposit before the SDK builds it: who
    /// deposits, each asset's token program, which interfaces the depositor
    /// creates, and the tree the outputs go to.
    fn plan_deposit(
        &self,
        deposits: Vec<DepositAmount>,
        depositor: Option<Pubkey>,
    ) -> Result<DepositPlan, WalletError> {
        let depositor = depositor.unwrap_or(self.owner);
        if deposits.is_empty() {
            return Err(DepositBuildError::EmptyBatch.into());
        }
        // Each entry is an asset of its own, so more entries than the pool
        // takes assets can never build: said before anything is read.
        if deposits.len() > MAX_DEPOSIT_ASSETS {
            return Err(DepositBuildError::TooManyAssets {
                count: deposits.len(),
                max: MAX_DEPOSIT_ASSETS,
            }
            .into());
        }
        if deposits.iter().any(|deposit| deposit.amount == 0) {
            return Err(WalletError::AmountZero);
        }

        let mut named = Vec::with_capacity(deposits.len());
        let mut created_spl_interfaces = Vec::new();
        let mut entries = Vec::with_capacity(deposits.len());
        for deposit in &deposits {
            let (asset, registered) = self.resolve_for_deposit(deposit.mint)?;
            if named
                .iter()
                .any(|kept: &DepositAmount| kept.mint.unwrap_or(SOL_MINT) == asset.mint)
            {
                return Err(WalletError::DuplicateDepositAsset { mint: asset.mint });
            }
            let source = match asset.token_program {
                None => DepositSource::Sol,
                Some(token_program) => {
                    if !registered {
                        self.check_spl_interface_creation(asset.mint, depositor)?;
                        created_spl_interfaces.push(asset.mint);
                    }
                    DepositSource::Spl {
                        mint: asset.mint,
                        token_program,
                        // The depositor's associated token account.
                        token_account: None,
                        create_interface: !registered,
                    }
                }
            };
            entries.push(DepositEntry {
                source,
                amount: deposit.amount,
                memo: None,
            });
            named.push(DepositAmount {
                mint: asset.token_program.map(|_| asset.mint),
                amount: deposit.amount,
            });
        }

        Ok(DepositPlan {
            depositor,
            tree: pda::tree(self.resolve_output_tree_id()?),
            entries,
            deposits: named,
            created_spl_interfaces,
        })
    }

    pub fn prepare_spend(
        &self,
        mint: Option<Pubkey>,
        payments: Vec<Payment>,
        fee_payer: Option<Pubkey>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<PreparedTransaction, WalletError> {
        let total = validate_payments(&payments)?;
        let payer = fee_payer.unwrap_or(self.owner);
        let asset = self.resolve_asset(mint)?;
        let recipients = self.verify_private_recipients(&payments)?;
        let created = self.missing_token_accounts(asset.mint, asset.token_program, &payments)?;

        let private_outputs = payments
            .iter()
            .filter(|p| matches!(p, Payment::Private { .. } | Payment::Shielded { .. }))
            .count();
        let (cap_with_change, cap_exact) = spend_input_caps(self.max_spend_inputs, private_outputs);
        let (inputs, guard) = self.scan_and_reserve(|utxos, reserved| {
            select_spend_inputs(
                utxos,
                asset.mint,
                total,
                reserved,
                cap_with_change,
                cap_exact,
            )
        })?;

        let mut tx = ConfidentialTransaction::new(inputs, payer)?;
        let mut settlements = Vec::new();
        for payment in &payments {
            let (address, amount) = match *payment {
                Payment::Private { recipient, amount } => (recipients[&recipient], amount),
                Payment::Shielded { recipient, amount } => (recipient, amount),
                Payment::Public { recipient, amount } => {
                    settlements.push(tx.withdraw_to(
                        asset.mint,
                        amount,
                        recipient,
                        asset.token_program,
                    )?);
                    continue;
                }
            };
            match asset.token_program {
                None => tx.transfer_sol(&address, amount)?,
                Some(_) => tx.transfer(&address, asset.mint, amount)?,
            };
        }
        let setup: Vec<_> = match asset.token_program {
            Some(token_program) => created
                .iter()
                .map(|&owner| {
                    CreateAssociatedTokenAccount {
                        payer,
                        owner,
                        mint: asset.mint,
                        token_program,
                    }
                    .instruction()
                })
                .collect(),
            None => Vec::new(),
        };
        let added_cu = CREATE_TOKEN_ACCOUNT_UNITS
            .saturating_mul(u32::try_from(setup.len()).unwrap_or(u32::MAX));
        let budget = with_priority_fee(
            add_compute_units(self.client.compute_budget(), added_cu),
            priority_fee_lamports,
        );

        let signed = SignedPrivateTransaction {
            transaction: tx.encrypt(&self.keys)?,
            settlement_transfers: settlements,
        };
        if !placeholder_size(
            &signed,
            payer,
            &setup,
            budget,
            self.client.expects_proof_attestation(),
        )?
        .fits()
        {
            return Err(WalletError::TransactionTooLarge);
        }
        let submission = Submission::new(&signed, payer, self.keys.nullifier_key());
        let unsigned = recompile_message(
            submission.finish_unsigned_sync(&self.client)?,
            payer,
            setup,
            Vec::new(),
            budget,
        )?;
        check_v1_size(&unsigned.message)?;

        // Read while the guard still holds: a failure here releases the inputs.
        let prepared_slot = self.client.get_slot()?;
        let id = guard.disarm();
        Ok(self.state().finish_preparing(
            id,
            Operation::Spend {
                mint: asset.mint,
                payments,
                created_token_accounts: created,
            },
            unsigned,
            prepared_slot,
        ))
    }

    pub fn prepare_merge(
        &self,
        mint: Option<Pubkey>,
        max_inputs: Option<usize>,
        fee_payer: Option<Pubkey>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<PreparedTransaction, WalletError> {
        let payer = fee_payer.unwrap_or(self.owner);
        let asset = self.resolve_asset(mint)?;
        let max_inputs = max_inputs
            .unwrap_or(MERGE_DEFAULT_INPUT_COUNT)
            .min(MAX_MERGE_INPUTS);

        let (inputs, guard) = self.scan_and_reserve(|utxos, reserved| {
            Ok(select_merge(utxos, asset.mint, max_inputs, reserved)?)
        })?;

        let merge = MergeTransaction::new(inputs)?
            .with_expiry(merge_expiry())
            .encrypt(&self.keys)?;
        let amount = merge.output_utxo.amount;
        let budget = with_priority_fee(
            ComputeBudgetConfig::new(MERGE_CU_LIMIT),
            self.effective_priority_fee(priority_fee_lamports),
        );
        let unsigned = MergeSubmission::new(
            &merge,
            self.owner,
            self.keys.shielded_address(),
            self.keys.nullifier_key(),
        )
        .finish_unsigned_sync(&self.client, payer)
        .map_err(|err| match err {
            ClientError::UserRegistryRecordNotFound { .. } => WalletError::MergingDisabled,
            ClientError::MergeNullifierKeyMismatch => {
                WalletError::RegistrationConflict { owner: self.owner }
            }
            other => other.into(),
        })?;
        let unsigned = recompile_message(unsigned, payer, Vec::new(), Vec::new(), budget)?;

        // Read while the guard still holds: a failure here releases the inputs.
        let prepared_slot = self.client.get_slot()?;
        let id = guard.disarm();
        Ok(self.state().finish_preparing(
            id,
            Operation::Merge {
                mint: asset.mint,
                amount,
            },
            unsigned,
            prepared_slot,
        ))
    }

    fn scan_and_reserve<'a>(
        &'a self,
        mut pick: impl FnMut(&[WalletUtxo], &HashSet<[u8; 32]>) -> Result<Vec<WalletUtxo>, WalletError>,
    ) -> Result<(Vec<WalletUtxo>, PreparingGuard<'a, R, I>), WalletError> {
        const MAX_SCAN_RETRIES: usize = 4;
        for _ in 0..MAX_SCAN_RETRIES {
            let epoch_before = self.state().settled_epoch;
            let utxos: Vec<WalletUtxo> = self.scan_raw()?.spendable.utxos().cloned().collect();
            let mut state = self.state();
            if state.settled_epoch != epoch_before {
                continue;
            }
            let reserved = state.reserved_nullifiers();
            let inputs = pick(&utxos, &reserved)?;
            let id = state.begin_preparing(self.id, inputs.iter().map(|u| u.nullifier).collect());
            return Ok((inputs, PreparingGuard::new(self, id)));
        }
        Err(WalletError::Client {
            message: "wallet state changed concurrently during scan; retry".into(),
        })
    }

    /// Verify every unique private recipient's shielded keys agree across both
    /// the Solana RPC and the caught-up indexer so neither server alone can
    /// redirect a private payment.
    fn verify_private_recipients(
        &self,
        payments: &[Payment],
    ) -> Result<HashMap<Pubkey, ShieldedAddress>, WalletError> {
        let mut unique = Vec::new();
        for payment in payments {
            if let Payment::Private { recipient, .. } = *payment {
                if !unique.contains(&recipient) {
                    unique.push(recipient);
                }
            }
        }
        if unique.is_empty() {
            return Ok(HashMap::new());
        }
        let records = unique
            .iter()
            .map(|&recipient| {
                fetch_user_record_optional_checked(&self.client, recipient)?
                    .ok_or(WalletError::RecipientNotRegistered { recipient })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let indexed = self
            .client
            .get_user_records(unique.clone(), Some(self.caught_up()?))?
            .records;
        if indexed.len() != unique.len() {
            return Err(ClientError::Rpc("inconsistent user records response".into()).into());
        }
        unique
            .into_iter()
            .zip(records)
            .zip(indexed)
            .map(|((recipient, record), indexed)| {
                let agrees = indexed.is_some_and(|indexed| {
                    indexed.nullifier_pubkey == record.nullifier_pubkey
                        && indexed.viewing_pubkey == record.viewing_pubkey
                });
                if !agrees {
                    return Err(WalletError::RecipientKeysMismatch { recipient });
                }
                Ok((
                    recipient,
                    resolved_address_from_record(recipient, &record)?.address,
                ))
            })
            .collect()
    }

    fn missing_token_accounts(
        &self,
        mint: Pubkey,
        token_program: Option<Pubkey>,
        payments: &[Payment],
    ) -> Result<Vec<Pubkey>, WalletError> {
        let Some(token_program) = token_program else {
            return Ok(Vec::new());
        };
        let mut missing = Vec::new();
        for payment in payments {
            if let Payment::Public { recipient, .. } = *payment {
                if !missing.contains(&recipient) {
                    let ata = pda::associated_token_address_with_program(
                        &recipient,
                        &mint,
                        &token_program,
                    );
                    if self.client.get_account(ata)?.is_none() {
                        missing.push(recipient);
                    }
                }
            }
        }
        Ok(missing)
    }

    fn check_spl_interface_creation(
        &self,
        mint: Pubkey,
        authority: Pubkey,
    ) -> Result<(), WalletError> {
        let address = pda::protocol_config();
        let account = self
            .client
            .get_account(address)?
            .filter(|account| account.owner == PROGRAM_ID_PUBKEY)
            .ok_or(ClientError::ProtocolConfigNotFound(address))?;
        let config = ProtocolConfig::from_account_bytes(&account.data)
            .map_err(|failure| ClientError::InvalidProtocolConfig(format!("{failure:?}")))?;
        if config.allows_permissionless_spl_interface_creation()
            || config.check_protocol_authority(&authority).is_ok()
        {
            Ok(())
        } else {
            Err(WalletError::AssetNotSupported { mint })
        }
    }

    fn resolve_output_tree_id(&self) -> Result<u16, WalletError> {
        let view_tag = self.keys.shielded_address().viewing_pubkey.u();
        let page = self.client.get_encrypted_utxos_by_tags(
            vec![view_tag],
            None,
            Some(1),
            HistoryFilters::default(),
            Some(self.caught_up()?),
        )?;
        Ok(page.output_tree_id.unwrap_or(0))
    }

    fn effective_priority_fee(&self, override_fee: Option<u64>) -> Option<u64> {
        override_fee.or(self.client.compute_budget().priority_fee_lamports)
    }
}

pub(crate) fn spend_input_caps(max_spend_inputs: usize, private_outputs: usize) -> (usize, usize) {
    let cap_with_change =
        max_spend_inputs.min(max_spend_inputs_for_outputs((private_outputs + 1).max(2)));
    let cap_exact = max_spend_inputs.min(max_spend_inputs_for_outputs(private_outputs.max(2)));
    (cap_with_change, cap_exact)
}

fn select_spend_inputs(
    utxos: &[WalletUtxo],
    mint: Pubkey,
    total: u64,
    reserved: &HashSet<[u8; 32]>,
    cap_with_change: usize,
    cap_exact: usize,
) -> Result<Vec<WalletUtxo>, WalletError> {
    let map_err = |err: TransactionError| match err {
        TransactionError::NoSpendableBalance { .. } => WalletError::InsufficientPrivateBalance {
            requested: total,
            available: 0,
        },
        other => other.into(),
    };
    if cap_exact == 0 {
        return Err(WalletError::TransactionTooLarge);
    }
    if cap_with_change == 0 {
        let greedy =
            select_spend_with_limit(utxos, mint, total, reserved, cap_exact).map_err(map_err)?;
        if greedy.iter().map(|u| u.utxo.amount).sum::<u64>() == total {
            return Ok(greedy);
        }
        if let Some(inputs) = select_exact(utxos, mint, total, reserved, cap_exact) {
            return Ok(inputs);
        }
        if !reserved.is_empty()
            && find_exact_spend(utxos, mint, total, &HashSet::new(), cap_exact).is_some()
        {
            return Err(WalletError::UtxosReserved { amount: total });
        }
        return Err(WalletError::TransactionTooLarge);
    }
    match select_spend_with_limit(utxos, mint, total, reserved, cap_with_change) {
        Ok(inputs) => Ok(inputs),
        Err(err) => {
            if cap_exact > cap_with_change
                && matches!(
                    err,
                    TransactionError::SpendNeedsMerge { .. }
                        | TransactionError::TooManyInputTrees { .. }
                )
            {
                if let Some(inputs) = find_exact_spend(utxos, mint, total, reserved, cap_exact) {
                    return Ok(inputs);
                }
            }
            let maybe_reserved_exact = matches!(
                err,
                TransactionError::InsufficientBalance { .. }
                    | TransactionError::NoSpendableBalance { .. }
                    | TransactionError::SpendNeedsMerge { .. }
                    | TransactionError::TooManyInputTrees { .. }
            );
            if !reserved.is_empty()
                && maybe_reserved_exact
                && find_exact_spend(utxos, mint, total, &HashSet::new(), cap_exact).is_some()
            {
                return Err(WalletError::UtxosReserved { amount: total });
            }
            Err(map_err(err))
        }
    }
}

fn find_exact_spend(
    utxos: &[WalletUtxo],
    mint: Pubkey,
    total: u64,
    excluded: &HashSet<[u8; 32]>,
    cap_exact: usize,
) -> Option<Vec<WalletUtxo>> {
    if let Ok(greedy) = select_spend_with_limit(utxos, mint, total, excluded, cap_exact) {
        if greedy.iter().map(|u| u.utxo.amount).sum::<u64>() == total {
            return Some(greedy);
        }
    }
    select_exact(utxos, mint, total, excluded, cap_exact)
}

fn select_exact(
    utxos: &[WalletUtxo],
    mint: Pubkey,
    total: u64,
    excluded: &HashSet<[u8; 32]>,
    max_inputs: usize,
) -> Option<Vec<WalletUtxo>> {
    let mut candidates: Vec<&WalletUtxo> = utxos
        .iter()
        .filter(|u| {
            u.utxo.asset.asset == mint
                && is_spend_eligible(u)
                && !excluded.contains(&u.nullifier)
                && u.utxo.amount <= total
        })
        .collect();
    candidates.sort_by_key(|u| (std::cmp::Reverse(u.utxo.amount), u.tree_id()));
    if max_inputs >= 1 && candidates.first().is_some_and(|u| u.utxo.amount == total) {
        return Some(vec![candidates[0].clone()]);
    }
    if max_inputs >= 2 && candidates.len() >= 2 {
        let (mut lo, mut hi) = (0usize, candidates.len() - 1);
        while lo < hi {
            match candidates[lo]
                .utxo
                .amount
                .saturating_add(candidates[hi].utxo.amount)
                .cmp(&total)
            {
                std::cmp::Ordering::Equal => {
                    return Some(vec![candidates[lo].clone(), candidates[hi].clone()]);
                }
                std::cmp::Ordering::Greater => lo += 1,
                std::cmp::Ordering::Less => hi -= 1,
            }
        }
    }
    if max_inputs < 3 {
        return None;
    }
    let mut suffix = vec![0u64; candidates.len() + 1];
    for i in (0..candidates.len()).rev() {
        suffix[i] = suffix[i + 1].saturating_add(candidates[i].utxo.amount);
    }
    let mut search = ExactSearch {
        candidates: &candidates,
        suffix: &suffix,
        max_inputs,
        picked: Vec::new(),
        trees: Vec::with_capacity(MAX_INPUT_TREES),
        budget: 256,
    };
    search
        .find(0, total)
        .then(|| search.picked.into_iter().cloned().collect())
}

struct ExactSearch<'a> {
    candidates: &'a [&'a WalletUtxo],
    suffix: &'a [u64],
    max_inputs: usize,
    picked: Vec<&'a WalletUtxo>,
    trees: Vec<u16>,
    budget: usize,
}

impl<'a> ExactSearch<'a> {
    fn find(&mut self, start: usize, remaining: u64) -> bool {
        if remaining == 0 {
            return true;
        }
        if self.picked.len() == self.max_inputs
            || self.budget == 0
            || start >= self.candidates.len()
            || self.suffix[start] < remaining
        {
            return false;
        }
        self.budget -= 1;
        let mut prev: Option<(u64, u16)> = None;
        for i in start..self.candidates.len() {
            let utxo = self.candidates[i];
            let amount = utxo.utxo.amount;
            if amount > remaining {
                continue;
            }
            if self.suffix[i] < remaining {
                break;
            }
            let tree = utxo.tree_id();
            if prev == Some((amount, tree)) {
                continue;
            }
            let added_tree = !self.trees.contains(&tree);
            if added_tree && self.trees.len() == MAX_INPUT_TREES {
                continue;
            }
            prev = Some((amount, tree));
            self.picked.push(utxo);
            if added_tree {
                self.trees.push(tree);
            }
            if self.find(i + 1, remaining - amount) {
                return true;
            }
            if added_tree {
                self.trees.pop();
            }
            self.picked.pop();
        }
        false
    }
}

fn validate_payments(payments: &[Payment]) -> Result<u64, WalletError> {
    if payments.is_empty() {
        return Err(WalletError::NoPayments);
    }
    payments.iter().try_fold(0u64, |total, payment| {
        if payment.amount() == 0 {
            return Err(WalletError::AmountZero);
        }
        total
            .checked_add(payment.amount())
            .ok_or_else(|| TransactionError::SelectedBalanceOverflow.into())
    })
}

pub(crate) fn placeholder_size(
    signed: &SignedPrivateTransaction,
    payer: Pubkey,
    setup: &[Instruction],
    budget: ComputeBudgetConfig,
    attested: bool,
) -> Result<TransactionSize, WalletError> {
    let mut proof = InstructionProof::placeholder(TransactProof::zeroed());
    if !attested {
        proof.attestation = None;
    }
    let (spends, padding) = placeholder_witnesses(&signed.transaction.input_utxos);
    let assembled = assemble(signed.transaction.clone(), &spends, &padding)?;
    let transact = Transact {
        payer,
        input_trees: assembled
            .input_tree_ids
            .iter()
            .copied()
            .map(pda::tree)
            .collect(),
        output_tree: pda::tree(signed.transaction.output_tree_id),
        owner_signers: signed.transaction.owner_signer_pubkeys()?,
        interface_transfer_accounts: signed.settlement_transfers.clone(),
        data: assembled.with_proof(proof),
    };
    let mut instructions = Vec::with_capacity(setup.len() + 1);
    instructions.extend_from_slice(setup);
    instructions.push(transact.instruction());
    Ok(transaction_size(&payer, &instructions, budget)?)
}

fn placeholder_witnesses(
    inputs: &[SppProofInputUtxo],
) -> (Vec<SpendProof>, Vec<NonInclusionProof>) {
    let context = |input: &SppProofInputUtxo| MerkleContext {
        tree_type: 0,
        tree: pda::tree(input.tree_id),
    };
    let nullifier = |input: &SppProofInputUtxo| NonInclusionProof {
        leaf: input.nullifier,
        merkle_context: context(input),
        path: vec![[0; 32]; NULLIFIER_TREE_HEIGHT],
        low_element: [0; 32],
        low_element_index: 0,
        high_element: [0; 32],
        high_element_index: 0,
        root: [0; 32],
        root_seq: 0,
        root_index: 0,
    };
    let (spent, padding): (Vec<_>, Vec<_>) =
        inputs.iter().partition(|input| input.requires_inclusion());
    let spends = spent
        .into_iter()
        .map(|input| SpendProof {
            state: MerkleProof {
                leaf: input.utxo_hash,
                merkle_context: context(input),
                path: vec![[0; 32]; STATE_TREE_HEIGHT],
                leaf_index: input.leaf_index,
                root: [0; 32],
                root_seq: 0,
                root_index: 0,
            },
            nullifier: nullifier(input),
        })
        .collect();
    (spends, padding.into_iter().map(nullifier).collect())
}

pub(crate) fn check_v1_size(message: &VersionedMessage) -> Result<(), WalletError> {
    const SIGNATURE_LEN: usize = 64;
    const VERSION_PREFIX_LEN: usize = 1;
    let VersionedMessage::V1(v1) = message else {
        return Err(ClientError::UnsupportedTransactionVersion.into());
    };
    let bytes = usize::from(v1.header.num_required_signatures)
        .checked_mul(SIGNATURE_LEN)
        .and_then(|s| s.checked_add(VERSION_PREFIX_LEN))
        .and_then(|s| s.checked_add(v1.size()))
        .ok_or(WalletError::TransactionTooLarge)?;
    if bytes > v1::MAX_TRANSACTION_SIZE || v1.account_keys.len() > usize::from(v1::MAX_ADDRESSES) {
        return Err(WalletError::TransactionTooLarge);
    }
    Ok(())
}

pub(crate) fn merge_expiry() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .saturating_add(MERGE_LIFETIME.as_secs())
}

fn is_merging_enabled(record: &UserRecord) -> bool {
    record.merge_encryption != MergeEncryptionScheme::Disabled
}

fn with_priority_fee(
    budget: ComputeBudgetConfig,
    priority_fee_lamports: Option<u64>,
) -> ComputeBudgetConfig {
    match priority_fee_lamports {
        Some(fee) => budget.with_priority_fee(fee),
        None => budget,
    }
}

fn add_compute_units(mut budget: ComputeBudgetConfig, extra: u32) -> ComputeBudgetConfig {
    budget.cu_limit = budget
        .cu_limit
        .saturating_add(extra)
        .min(MAX_COMPUTE_UNIT_LIMIT);
    budget
}

fn recompile_message(
    unsigned: UnsignedMessage,
    payer: Pubkey,
    leading: Vec<Instruction>,
    trailing: Vec<Instruction>,
    budget: ComputeBudgetConfig,
) -> Result<UnsignedMessage, WalletError> {
    if leading.is_empty() && trailing.is_empty() && unsigned.compute_budget == budget {
        return Ok(unsigned);
    }
    let mut instructions = leading;
    instructions.extend(unsigned.instructions.iter().cloned());
    instructions.extend(trailing);
    if unsigned.compute_budget == budget {
        return Ok(unsigned.with_instructions(instructions)?);
    }
    let blockhash = Hash::new_from_array(unsigned.message.recent_blockhash().to_bytes());
    Ok(UnsignedMessage::compile(
        &payer,
        instructions,
        (blockhash, unsigned.last_valid_block_height),
        budget,
    )?)
}
