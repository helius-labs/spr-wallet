//! The bindings' own behaviour, driven from Rust as Swift and Kotlin drive
//! them: a transport the application implements, calls that run on the
//! library's threads, failures as data. What the wallet reads, proves and
//! reserves is `spr-wallet`'s to test.

mod support;

use std::{collections::HashMap, sync::Arc};

use futures::executor::block_on;
use solana_keypair::Keypair;
use solana_signature::Signature;
use solana_signer::Signer;
use spr_transaction::Mint;
use spr_uniffi::{
    ActivityEntry, ActivityKind, Operation, PendingStatus, RegistrationStatus, ScanResult,
    SprTransport, SprWallet, TokenBalance, TransactionOutcome, TransactionSignature, WalletError,
};
use spr_user_registry_interface::user_registry_program_id;
use support::{
    config, config_at, deposit_page, deposit_page_of, signature, user_record, Transport,
    LAST_VALID_BLOCK_HEIGHT, RPC_SLOT,
};

fn open(signer: &Keypair, transport: Arc<Transport>) -> Result<Arc<SprWallet>, WalletError> {
    block_on(SprWallet::open(
        config(),
        signer.pubkey().to_string(),
        signature(signer),
        transport,
    ))
}

/// A deposit of SOL alone.
fn sol(amount: u64) -> Vec<spr_uniffi::DepositAmount> {
    vec![spr_uniffi::DepositAmount { mint: None, amount }]
}

fn scan(wallet: &SprWallet) -> Result<ScanResult, WalletError> {
    block_on(wallet.scan())
}

/// Each balance as its mint, amount and UTXO count.
fn holdings(balances: &[TokenBalance]) -> Vec<(Option<String>, u64, u64)> {
    balances
        .iter()
        .map(|balance| (balance.mint.clone(), balance.amount, balance.utxos))
        .collect()
}

#[test]
fn a_call_reaches_the_chain_through_the_applications_transport() {
    let transport = Transport::empty();
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();
    assert!(
        transport.seen.lock().unwrap().is_empty(),
        "opening asks nothing"
    );

    let status = block_on(wallet.registration_status()).unwrap();

    assert_eq!(status, RegistrationStatus::NotRegistered);
    assert_eq!(transport.methods(false), ["getAccountInfo"]);
    assert!(transport.methods(true).is_empty());
    let caller = std::thread::current().id();
    let seen = transport.seen.lock().unwrap();
    assert!(seen.iter().all(|(_, _, thread)| *thread != caller));
}

#[test]
fn a_scan_reads_the_indexer_at_the_rpcs_slot() {
    let transport = Transport::empty();
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();

    let result = scan(&wallet).unwrap();

    assert!(result.balances.is_empty(), "{:?}", result.balances);
    assert!(result.activity.is_empty());
    assert!(result.spendable_utxos.is_empty());
    assert!(result.unresolved_asset_ids.is_empty());
    assert!(result.unresolved_mints.is_empty());
    assert_eq!(transport.methods(false), ["getSlot", "getSlot"]);
    let asked = transport.methods(true);
    assert!(
        asked.contains(&"getShieldedTransactionsByTags".to_string()),
        "{asked:?}"
    );
    // Every answer is required to hold the slot the RPC was at.
    let required = transport.required.lock().unwrap().clone();
    assert!(!required.is_empty());
    assert!(
        required.iter().all(|slot| *slot == Some(RPC_SLOT)),
        "{required:?}"
    );
}

#[test]
fn a_deposit_reads_as_a_balance_activity_and_spendable_utxo() {
    let signer = Keypair::new();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();
    let keys = block_on(wallet.export_keys()).unwrap();
    *transport.deposits.lock().unwrap() = Some(deposit_page(&signer, &keys, 1_500, 3));

    let result = scan(&wallet).unwrap();

    assert_eq!(holdings(&result.balances), [(None, 1_500, 1)]);
    let deposited = ActivityEntry {
        kind: ActivityKind::Deposit,
        mint: None,
        amount: 1_500,
        signature: Signature::from([9; 64]).to_string(),
        slot: 3,
        recipients: vec![],
        index: 1,
    };
    assert_eq!(result.activity, std::slice::from_ref(&deposited));
    assert!(result.unresolved_asset_ids.is_empty());
    assert_eq!(result.spendable_utxos.len(), 1);
    assert_eq!(
        (
            result.spendable_utxos[0].mint.as_deref(),
            result.spendable_utxos[0].amount
        ),
        (None, 1_500)
    );
    // The UTXO's nullifier was looked for among the spends.
    let asked = transport.methods(true);
    assert!(
        asked.contains(&"getShieldedTransactionsByNullifiers".to_string()),
        "{asked:?}"
    );
}

#[test]
fn a_checkpoint_is_exported_for_the_application_to_keep_and_hand_back() {
    let signer = Keypair::new();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();
    let keys = block_on(wallet.export_keys()).unwrap();
    *transport.deposits.lock().unwrap() = Some(deposit_page(&signer, &keys, 1_500, 3));

    // Nothing to keep before a scan; after it, the account's history
    // through the slot the scan was final at.
    assert_eq!(block_on(wallet.export_checkpoint()), Ok(None));
    scan(&wallet).unwrap();
    let kept = block_on(wallet.export_checkpoint()).unwrap().unwrap();
    assert_eq!((kept.through, kept.transactions), (RPC_SLOT, 1));

    // The same account opened again takes it, and reads the same balance.
    let later = open(&signer, Arc::clone(&transport)).unwrap();
    assert_eq!(
        block_on(later.restore_checkpoint(kept.bytes.clone())),
        Ok(true)
    );
    assert_eq!(
        holdings(&scan(&later).unwrap().balances),
        [(None, 1_500, 1)]
    );
    assert_eq!(
        block_on(later.restore_checkpoint(kept.bytes.clone())),
        Ok(false)
    );

    // Another account does not, and neither does anything that is no
    // checkpoint: both are a failure the application can tell apart.
    let other = open(&Keypair::new(), Transport::empty()).unwrap();
    assert_eq!(
        block_on(other.restore_checkpoint(kept.bytes)),
        Err(WalletError::InvalidScanCheckpoint)
    );
    assert_eq!(
        block_on(other.restore_checkpoint(vec![1, 2, 3])),
        Err(WalletError::InvalidScanCheckpoint)
    );
}

#[test]
fn a_token_is_read_once_the_pools_registrations_name_it() {
    let signer = Keypair::new();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();
    let keys = block_on(wallet.export_keys()).unwrap();
    let token = Mint::new(Keypair::new().pubkey(), 2);
    *transport.deposits.lock().unwrap() = Some(deposit_page_of(&signer, &keys, token, 1_500, 3));
    *transport.registrations.lock().unwrap() = vec![(token.asset, token.asset_id)];
    let held = [(Some(token.asset.to_string()), 1_500, 1)];

    // No mint list to configure: the scan lists the pool's registrations
    // for the asset it does not know.
    assert_eq!(holdings(&scan(&wallet).unwrap().balances), held);
    assert_eq!(transport.asked_of_rpc("getProgramAccounts"), 1);

    // The wallet keeps the registry while it is open: the next scan lists nothing.
    assert_eq!(holdings(&scan(&wallet).unwrap().balances), held);
    assert_eq!(transport.asked_of_rpc("getProgramAccounts"), 1);
}

#[test]
fn reads_run_side_by_side() {
    let transport = Transport::holding();
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();

    let readers: Vec<_> = (0..2)
        .map(|_| {
            let wallet = Arc::clone(&wallet);
            std::thread::spawn(move || block_on(wallet.registration_status()))
        })
        .collect();
    // Both are asking while neither has an answer.
    transport.wait_for_requests(2);
    transport.release();

    for reader in readers {
        assert_eq!(
            reader.join().unwrap(),
            Ok(RegistrationStatus::NotRegistered)
        );
    }
}

#[test]
fn discard_refuses_new_calls_at_once_and_waits_for_the_running_one() {
    let transport = Transport::holding_the_first();
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();

    let running = {
        let wallet = Arc::clone(&wallet);
        std::thread::spawn(move || block_on(wallet.registration_status()))
    };
    transport.wait_for_requests(1);
    let discarding = {
        let wallet = Arc::clone(&wallet);
        std::thread::spawn(move || block_on(wallet.discard()))
    };
    // `discard` has been called once a new call is refused.
    let ask = || {
        let wallet = Arc::clone(&wallet);
        let (answered, answer) = std::sync::mpsc::channel();
        std::thread::spawn(move || answered.send(block_on(wallet.registration_status())));
        answer.recv_timeout(std::time::Duration::from_millis(100))
    };
    let refused = (0..500).any(|_| match ask() {
        Ok(Err(WalletError::WalletClosed)) => true,
        Ok(answer) => {
            assert_eq!(answer, Ok(RegistrationStatus::NotRegistered));
            false
        }
        Err(_) => false,
    });
    assert!(refused, "a call after discard is refused");
    assert!(
        !discarding.is_finished(),
        "the running call still has the wallet"
    );

    transport.release();

    assert_eq!(
        running.join().unwrap(),
        Ok(RegistrationStatus::NotRegistered)
    );
    discarding.join().unwrap();
    assert_eq!(
        block_on(wallet.export_keys()).err(),
        Some(WalletError::WalletClosed)
    );
    // Public, and no call into the wallet.
    assert!(!wallet.shielded_address().is_empty());
    // Discarding again is a no-op.
    block_on(wallet.discard());
}

#[test]
fn an_rpc_that_refuses_fails_the_call_without_naming_its_url() {
    // A key in the path and one spelled another way: neither is `api-key=`.
    let rpc_url = "https://rpc.example/v2/path-secret?API-KEY=query-secret";
    let transport = Transport::empty();
    *transport.rpc_refusal.lock().unwrap() = Some((500, HashMap::new()));
    let signer = Keypair::new();
    let wallet = block_on(SprWallet::open(
        config_at(rpc_url),
        signer.pubkey().to_string(),
        signature(&signer),
        Arc::clone(&transport) as Arc<dyn SprTransport>,
    ))
    .unwrap();

    let failure = block_on(wallet.registration_status()).unwrap_err();

    let WalletError::Client { reason } = &failure else {
        panic!("{failure:?}");
    };
    assert!(reason.contains("500"), "{reason}");
    assert!(!reason.contains("secret"), "{reason}");
}

#[test]
fn a_rate_limited_rpc_fails_the_call_within_seconds() {
    let transport = Transport::empty();
    let wait = HashMap::from([("retry-after".to_string(), "100".to_string())]);
    *transport.rpc_refusal.lock().unwrap() = Some((429, wait));
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();

    let started = std::time::Instant::now();
    let failure = block_on(wallet.registration_status()).unwrap_err();

    assert!(matches!(failure, WalletError::Client { .. }), "{failure:?}");
    // Asked again a few times, half a second apart, not after 100 seconds.
    assert!(transport.methods(false).len() > 1);
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
}

/// The message of a prepared transaction, parsed.
fn parsed(message: &[u8]) -> solana_message::VersionedMessage {
    wincode::deserialize(message).unwrap()
}

#[test]
fn registration_is_prepared_signed_by_the_application_and_sent() {
    let signer = Keypair::new();
    let account = signer.pubkey().to_string();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();
    let keys = block_on(wallet.export_keys()).unwrap();

    // No record yet: the record, with its merge opt-in, is the transaction.
    let pending = block_on(wallet.prepare_registration(true, None, None))
        .unwrap()
        .unwrap();
    assert_eq!(
        pending.operation(),
        Operation::Registration {
            enable_merging: true
        }
    );
    assert_eq!(pending.signers(), std::slice::from_ref(&account));
    assert_eq!(pending.fee_payer(), account);
    assert_eq!(pending.last_valid_block_height(), LAST_VALID_BLOCK_HEIGHT);
    let message = pending.message();
    let compiled = parsed(&message);
    assert!(matches!(compiled, solana_message::VersionedMessage::V1(_)));
    let programs: Vec<_> = compiled
        .instructions()
        .iter()
        .map(|instruction| {
            compiled.static_account_keys()[usize::from(instruction.program_id_index)]
        })
        .collect();
    assert!(
        programs.contains(&user_registry_program_id()),
        "{programs:?}"
    );

    // The wallet signs nothing: the application's signature sends it.
    let signature = signer.sign_message(&message);
    assert_eq!(
        block_on(wallet.submit(Arc::clone(&pending), vec![vec![7; 64]])),
        Err(WalletError::SignatureInvalid)
    );
    assert_eq!(
        block_on(wallet.submit(Arc::clone(&pending), Vec::new())),
        Err(WalletError::SignatureCountMismatch {
            expected: 1,
            got: 0
        })
    );
    assert!(transport.sent.lock().unwrap().is_empty());
    assert_eq!(
        block_on(wallet.submit(pending, vec![signature.as_ref().to_vec()])),
        Ok(TransactionOutcome::Confirmed {
            signature: signature.to_string(),
            slot: RPC_SLOT,
        })
    );
    let sent = transport.sent.lock().unwrap().clone();
    let transaction: solana_transaction::versioned::VersionedTransaction =
        wincode::deserialize(&sent[0]).unwrap();
    assert_eq!(transaction.signatures, [signature]);
    assert_eq!(transaction.message.serialize(), message);

    // The record without its merge opt-in: the opt-in is its own transaction.
    let record = |nullifier_pubkey: &[u8], merging| {
        user_record(&signer, nullifier_pubkey, &keys.viewing_public_key, merging)
    };
    *transport.account.lock().unwrap() = Some(record(&keys.nullifier_public_key, false));
    assert_eq!(
        block_on(wallet.registration_status()),
        Ok(RegistrationStatus::Registered {
            merging_enabled: false
        })
    );
    assert!(block_on(wallet.prepare_registration(false, None, None))
        .unwrap()
        .is_none());
    let opt_in = block_on(wallet.prepare_merging(true, None, None))
        .unwrap()
        .unwrap();
    assert_eq!(opt_in.operation(), Operation::Merging { enabled: true });
    assert_eq!(opt_in.signers(), std::slice::from_ref(&account));

    // A sponsor pays the opt-in's fee; the account signs beside it.
    let sponsor = Keypair::new().pubkey().to_string();
    let sponsored = block_on(wallet.prepare_merging(true, Some(sponsor.clone()), None))
        .unwrap()
        .unwrap();
    assert_eq!(sponsored.fee_payer(), sponsor);
    assert_eq!(sponsored.signers(), [sponsor, account.clone()]);
    assert_eq!(
        block_on(wallet.prepare_merging(true, Some("not a key".into()), None)).err(),
        Some(WalletError::InvalidPubkey {
            value: "not a key".into()
        })
    );

    // Both on chain: nothing is left.
    *transport.account.lock().unwrap() = Some(record(&keys.nullifier_public_key, true));
    assert_eq!(
        block_on(wallet.registration_status()),
        Ok(RegistrationStatus::Registered {
            merging_enabled: true
        })
    );
    assert!(block_on(wallet.prepare_merging(true, None, None))
        .unwrap()
        .is_none());

    // A record with other keys is a conflict, said as one.
    let another = block_on(
        open(&Keypair::new(), Transport::empty())
            .unwrap()
            .export_keys(),
    )
    .unwrap();
    *transport.account.lock().unwrap() = Some(record(&another.nullifier_public_key, true));
    assert_eq!(
        block_on(wallet.registration_status()),
        Ok(RegistrationStatus::Conflict)
    );
    assert_eq!(
        block_on(wallet.prepare_registration(false, None, None)).err(),
        Some(WalletError::RegistrationConflict { owner: account })
    );
}

#[test]
fn deposit_can_be_cancelled_or_signed_externally_and_reconciled() {
    let signer = Keypair::new();
    let account = signer.pubkey().to_string();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();

    let deposit = block_on(wallet.prepare_deposit(sol(1_000), None, None, None)).unwrap();
    assert_eq!(
        deposit.operation(),
        Operation::Deposit {
            depositor: account.clone(),
            deposits: sol(1_000),
            created_spl_interfaces: Vec::new(),
        }
    );
    assert_eq!(deposit.signers(), std::slice::from_ref(&account));
    assert_eq!(block_on(wallet.cancel(Arc::clone(&deposit))), Ok(()));
    assert_eq!(
        block_on(wallet.cancel(deposit)),
        Err(WalletError::UnknownPendingTransaction)
    );

    // Another account's funds with a sponsor paying: those two sign, and the
    // wallet's own account is not asked.
    let depositor = Keypair::new().pubkey().to_string();
    let sponsor = Keypair::new().pubkey().to_string();
    let funded = block_on(wallet.prepare_deposit(
        sol(500),
        Some(depositor.clone()),
        Some(sponsor.clone()),
        None,
    ))
    .unwrap();
    assert_eq!(funded.fee_payer(), sponsor);
    assert_eq!(funded.signers(), [sponsor, depositor.clone()]);
    assert_eq!(
        funded.operation(),
        Operation::Deposit {
            depositor: depositor.clone(),
            deposits: sol(500),
            created_spl_interfaces: Vec::new(),
        }
    );

    // The same deposit as its instructions, for a transaction the
    // application builds itself.
    let built = block_on(wallet.deposit_instructions(sol(500), Some(depositor.clone()))).unwrap();
    assert_eq!(built.depositor, depositor);
    assert_eq!(built.deposits, sol(500));
    assert!(built.created_spl_interfaces.is_empty());
    assert_eq!(built.instructions.len(), 1);
    let signers: Vec<&str> = built.instructions[0]
        .accounts
        .iter()
        .filter(|meta| meta.is_signer)
        .map(|meta| meta.pubkey.as_str())
        .collect();
    assert_eq!(signers, [depositor.as_str()]);

    // An asset named twice and a malformed mint are refused as data.
    let twice = [sol(1), sol(2)].concat();
    assert_eq!(
        block_on(wallet.prepare_deposit(twice, None, None, None)).err(),
        Some(WalletError::DuplicateDepositAsset { mint: None })
    );
    let malformed = vec![spr_uniffi::DepositAmount {
        mint: Some("not a mint".into()),
        amount: 1,
    }];
    assert_eq!(
        block_on(wallet.deposit_instructions(malformed, None)).err(),
        Some(WalletError::InvalidPubkey {
            value: "not a mint".into()
        })
    );

    // Sign for external broadcast, then reconcile.
    let registration = block_on(wallet.prepare_registration(false, None, None))
        .unwrap()
        .unwrap();
    let message = registration.message();
    let sig = signer.sign_message(&message);
    let wire = block_on(wallet.signed_transaction(
        Arc::clone(&registration),
        vec![TransactionSignature {
            signer: account,
            signature: sig.as_ref().to_vec(),
        }],
    ))
    .unwrap();
    assert_eq!(wire.len(), message.len() + 64);
    assert_eq!(
        block_on(wallet.reconcile(registration)),
        Ok(TransactionOutcome::Confirmed {
            signature: sig.to_string(),
            slot: RPC_SLOT,
        })
    );
}

#[test]
fn a_shielded_address_is_paid_without_asking_the_registry() {
    let transport = Transport::empty();
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();
    let stranger = Keypair::new();
    let address = open(&stranger, Transport::empty())
        .unwrap()
        .shielded_address();
    use spr_uniffi::Payment;
    let pay = |payment: Payment| {
        block_on(wallet.prepare_spend(vec![payment], None, None, None))
            .map(|_| ())
            .err()
    };

    // Nobody registered the stranger: its account cannot be paid.
    assert_eq!(
        pay(Payment::Private {
            recipient: stranger.pubkey().to_string(),
            amount: 1,
        }),
        Some(WalletError::RecipientNotRegistered {
            recipient: stranger.pubkey().to_string()
        })
    );

    // Its shielded address is taken as given, so the spend gets as far as
    // this wallet's own balance, which is empty.
    assert_eq!(
        pay(Payment::Shielded {
            recipient: address,
            amount: 1,
        }),
        Some(WalletError::InsufficientPrivateBalance {
            requested: 1,
            available: 0,
        })
    );

    // A Solana address is not a shielded one.
    let account = stranger.pubkey().to_string();
    assert_eq!(
        pay(Payment::Shielded {
            recipient: account.clone(),
            amount: 1,
        }),
        Some(WalletError::InvalidShieldedAddress {
            value: account.clone()
        })
    );
    assert_eq!(
        block_on(wallet.check_shielded_address(account.clone())),
        Err(WalletError::InvalidShieldedAddress { value: account })
    );
}

#[test]
fn a_handed_shielded_address_is_checked_before_it_is_paid() {
    use spr_uniffi::RegisteredAddress;
    let transport = Transport::empty();
    let wallet = open(&Keypair::new(), Arc::clone(&transport)).unwrap();
    let stranger = Keypair::new();
    let theirs = open(&stranger, Transport::empty()).unwrap();
    let address = theirs.shielded_address();

    // Neither the RPC nor the indexer has a record of the account.
    assert_eq!(
        block_on(wallet.check_shielded_address(address.clone())),
        Ok(RegisteredAddress::NotRegistered)
    );
    assert!(transport
        .methods(true)
        .contains(&"getUserRecords".to_string()));

    // The RPC has one and the indexer does not: neither is believed.
    let keys = block_on(theirs.export_keys()).unwrap();
    *transport.account.lock().unwrap() = Some(user_record(
        &stranger,
        &keys.nullifier_public_key,
        &keys.viewing_public_key,
        false,
    ));
    assert_eq!(
        block_on(wallet.check_shielded_address(address)),
        Err(WalletError::RecipientKeysMismatch {
            recipient: stranger.pubkey().to_string()
        })
    );
}

#[test]
fn wallet_keys_debug_redacts_private_fields() {
    let keys = spr_uniffi::WalletKeys {
        owner: Keypair::new().pubkey().to_string(),
        viewing_private_key: vec![111; 32],
        viewing_public_key: vec![2; 33],
        nullifier_private_key: vec![112; 31],
        nullifier_public_key: vec![4; 32],
        retired_viewing_private_keys: vec![vec![113; 32]],
    };
    let formatted = format!("{keys:?}");
    for pattern in ["111, 111", "112, 112", "113, 113"] {
        assert!(!formatted.contains(pattern), "exposed secret: {formatted}");
    }
    assert!(formatted.contains("<redacted>"));
    assert!(formatted.contains("<1 redacted>"));
}

#[test]
fn open_with_keys_rejects_mismatched_owner() {
    let signer = Keypair::new();
    let other = Keypair::new();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();
    let keys = block_on(wallet.export_keys()).unwrap();
    assert_eq!(keys.owner, signer.pubkey().to_string());
    assert_eq!(
        block_on(SprWallet::open_with_keys(
            config(),
            other.pubkey().to_string(),
            keys,
            transport,
        ))
        .err(),
        Some(WalletError::InvalidWalletKeys)
    );
}

#[test]
fn pending_journal_restores_across_restart_and_abandons_expired_external() {
    let signer = Keypair::new();
    let sponsor = Keypair::new();
    let other = Keypair::new();
    let transport = Transport::empty();
    let wallet = open(&signer, Arc::clone(&transport)).unwrap();

    // Prepare a sponsored registration and export partially signed (External).
    let reg =
        block_on(wallet.prepare_registration(false, Some(sponsor.pubkey().to_string()), None))
            .unwrap()
            .unwrap();
    let owner_sig = signer.sign_message(&reg.message());
    block_on(wallet.signed_transaction(
        Arc::clone(&reg),
        vec![TransactionSignature {
            signer: signer.pubkey().to_string(),
            signature: owner_sig.as_ref().to_vec(),
        }],
    ))
    .unwrap();

    let listed = block_on(wallet.pending_transactions()).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, reg.pending_id());
    assert_eq!(listed[0].status, PendingStatus::External);

    let journal = block_on(wallet.export_pending()).unwrap();
    assert!(!journal.is_empty());

    // Another owner refuses the journal.
    let other_wallet = open(&other, Arc::clone(&transport)).unwrap();
    assert_eq!(
        block_on(other_wallet.restore_pending(journal.clone())),
        Err(WalletError::InvalidPendingJournal)
    );

    // Reopen fresh wallet (simulating restart) and restore.
    let reopened = open(&signer, Arc::clone(&transport)).unwrap();
    let ids = block_on(reopened.restore_pending(journal)).unwrap();
    assert_eq!(ids.len(), 1);

    // Abandon refused before expiry.
    *transport.block_height.lock().unwrap() = LAST_VALID_BLOCK_HEIGHT;
    assert_eq!(
        block_on(reopened.abandon(ids[0].clone())),
        Err(WalletError::PendingNotExpired {
            current_height: LAST_VALID_BLOCK_HEIGHT,
            last_valid_block_height: LAST_VALID_BLOCK_HEIGHT,
        })
    );

    // Once block height passes expiry, abandon releases the entry.
    *transport.block_height.lock().unwrap() = LAST_VALID_BLOCK_HEIGHT + 1;
    assert_eq!(block_on(reopened.abandon(ids[0].clone())), Ok(None));
    assert!(block_on(reopened.pending_transactions())
        .unwrap()
        .is_empty());
}
