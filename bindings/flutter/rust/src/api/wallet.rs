//! Flutter Rust Bridge wallet handle over [`spr_wallet::Wallet<SolanaRpc>`].

use flutter_rust_bridge::{frb, DartFnFuture};
use spr_client::SolanaRpc;
use spr_wallet::ReconcileTarget;

use crate::api::{
    error::WalletError,
    transport::{self, TransportOutcome},
    types::{
        parse_opt_pubkey, parse_pending_id, parse_pubkey, parse_signature_bytes,
        parse_signature_str, Operation, Payment, PendingTransaction, RegistrationStatus,
        ScanResult, TransactionOutcome, TransactionSignature, TransportRequest, WalletConfig,
        WalletKeys,
    },
};

#[frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

/// The version of the Zolana SDK these bindings were built with.
#[frb(sync)]
pub fn sdk_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// The Zolana off-chain derivation message `solana_pubkey` signs once with
/// Ed25519 to open its wallet.
pub fn derivation_message(solana_pubkey: String) -> Result<Vec<u8>, WalletError> {
    let owner = parse_pubkey(&solana_pubkey)?;
    Ok(spr_wallet::derivation_message(&owner))
}

/// Immutable unsigned transaction returned by `prepare_*` calls.
#[frb(opaque)]
pub struct PreparedTransaction(spr_wallet::PreparedTransaction);

impl PreparedTransaction {
    #[frb(sync, getter)]
    pub fn pending_id(&self) -> String {
        self.0.id().to_string()
    }

    #[frb(sync, getter)]
    pub fn operation(&self) -> Operation {
        Operation::from(self.0.operation())
    }

    #[frb(sync, getter)]
    pub fn fee_payer(&self) -> String {
        self.0.fee_payer().to_string()
    }

    #[frb(sync, getter)]
    pub fn last_valid_block_height(&self) -> u64 {
        self.0.last_valid_block_height()
    }

    #[frb(sync, getter)]
    pub fn message(&self) -> Vec<u8> {
        self.0.message_bytes()
    }

    #[frb(sync, getter)]
    pub fn priority_fee_lamports(&self) -> u64 {
        self.0.priority_fee_lamports()
    }

    #[frb(sync, getter)]
    pub fn signers(&self) -> Vec<String> {
        self.0.signers().iter().map(ToString::to_string).collect()
    }
}

/// Native wallet handle owned by Dart's `SprWallet`.
#[frb(opaque)]
pub struct Wallet(spr_wallet::Wallet<SolanaRpc>);

fn apply_config(
    wallet: spr_wallet::Wallet<SolanaRpc>,
    config: &WalletConfig,
) -> Result<spr_wallet::Wallet<SolanaRpc>, WalletError> {
    match config.max_spend_inputs {
        Some(max) => Ok(wallet.with_max_spend_inputs(max as usize)?),
        None => Ok(wallet),
    }
}

impl Wallet {
    pub fn open(
        config: WalletConfig,
        solana_pubkey: String,
        derivation_signature: Vec<u8>,
        transport: impl Fn(TransportRequest) -> DartFnFuture<TransportOutcome> + Send + Sync + 'static,
    ) -> Result<Self, WalletError> {
        let owner = parse_pubkey(&solana_pubkey)?;
        let client = transport::build_client(&config, transport)?;
        let wallet =
            spr_wallet::Wallet::from_derivation_signature(owner, &derivation_signature, client)?;
        Ok(Self(apply_config(wallet, &config)?))
    }

    pub fn open_with_keys(
        config: WalletConfig,
        solana_pubkey: String,
        keys: WalletKeys,
        transport: impl Fn(TransportRequest) -> DartFnFuture<TransportOutcome> + Send + Sync + 'static,
    ) -> Result<Self, WalletError> {
        let owner = parse_pubkey(&solana_pubkey)?;
        let keys = keys.try_into()?;
        let client = transport::build_client(&config, transport)?;
        let wallet = spr_wallet::Wallet::from_keys(owner, keys, client)?;
        Ok(Self(apply_config(wallet, &config)?))
    }

    #[frb(sync)]
    pub fn shielded_address(&self) -> String {
        self.0.shielded_address().to_string()
    }

    pub fn export_keys(&self) -> WalletKeys {
        self.0.export_keys().into()
    }

    pub fn registration_status(&self) -> Result<RegistrationStatus, WalletError> {
        Ok(self.0.registration_status()?.into())
    }

    pub fn scan(&self) -> Result<ScanResult, WalletError> {
        Ok(self.0.scan()?.into())
    }

    pub fn prepare_registration(
        &self,
        enable_merging: bool,
        fee_payer: Option<String>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<Option<PreparedTransaction>, WalletError> {
        let fee_payer = parse_opt_pubkey(fee_payer)?;
        Ok(self
            .0
            .prepare_registration(enable_merging, fee_payer, priority_fee_lamports)?
            .map(PreparedTransaction))
    }

    pub fn prepare_merging(
        &self,
        enabled: bool,
        priority_fee_lamports: Option<u64>,
    ) -> Result<Option<PreparedTransaction>, WalletError> {
        Ok(self
            .0
            .prepare_merging(enabled, None, priority_fee_lamports)?
            .map(PreparedTransaction))
    }

    pub fn prepare_deposit(
        &self,
        mint: Option<String>,
        amount: u64,
        priority_fee_lamports: Option<u64>,
    ) -> Result<PreparedTransaction, WalletError> {
        let mint = parse_opt_pubkey(mint)?;
        Ok(PreparedTransaction(self.0.prepare_deposit(
            vec![spr_wallet::DepositAmount::new(mint, amount)],
            None,
            None,
            priority_fee_lamports,
        )?))
    }

    pub fn prepare_spend(
        &self,
        payments: Vec<Payment>,
        mint: Option<String>,
        fee_payer: Option<String>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<PreparedTransaction, WalletError> {
        let mint = parse_opt_pubkey(mint)?;
        let fee_payer = parse_opt_pubkey(fee_payer)?;
        let payments = payments
            .into_iter()
            .map(spr_wallet::Payment::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(PreparedTransaction(self.0.prepare_spend(
            mint,
            payments,
            fee_payer,
            priority_fee_lamports,
        )?))
    }

    pub fn prepare_merge(
        &self,
        mint: Option<String>,
        max_inputs: Option<u32>,
        fee_payer: Option<String>,
        priority_fee_lamports: Option<u64>,
    ) -> Result<PreparedTransaction, WalletError> {
        let mint = parse_opt_pubkey(mint)?;
        let fee_payer = parse_opt_pubkey(fee_payer)?;
        let max_inputs = max_inputs.map(|m| m as usize);
        Ok(PreparedTransaction(self.0.prepare_merge(
            mint,
            max_inputs,
            fee_payer,
            priority_fee_lamports,
        )?))
    }

    pub fn submit(
        &self,
        pending: &PreparedTransaction,
        signatures: Vec<Vec<u8>>,
    ) -> Result<TransactionOutcome, WalletError> {
        let sigs = signatures
            .iter()
            .map(|bytes| parse_signature_bytes(bytes))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.0.submit(pending.0.id(), &sigs)?.into())
    }

    pub fn signed_transaction(
        &self,
        pending: &PreparedTransaction,
        signatures: Vec<TransactionSignature>,
    ) -> Result<Vec<u8>, WalletError> {
        let pairs = signatures
            .iter()
            .map(|sig| {
                Ok((
                    parse_pubkey(&sig.signer)?,
                    parse_signature_bytes(&sig.signature)?,
                ))
            })
            .collect::<Result<Vec<_>, WalletError>>()?;
        Ok(self.0.signed_transaction(pending.0.id(), &pairs)?)
    }

    pub fn reconcile(
        &self,
        pending: &PreparedTransaction,
    ) -> Result<TransactionOutcome, WalletError> {
        Ok(self.0.reconcile(pending.0.id())?.into())
    }

    pub fn reconcile_external(
        &self,
        pending: &PreparedTransaction,
        signature: String,
    ) -> Result<TransactionOutcome, WalletError> {
        let signature = parse_signature_str(&signature)?;
        Ok(self
            .0
            .reconcile(ReconcileTarget::External {
                id: pending.0.id(),
                signature,
            })?
            .into())
    }

    pub fn reconcile_signature(
        &self,
        signature: String,
        last_valid_block_height: Option<u64>,
        needs_indexing: bool,
    ) -> Result<TransactionOutcome, WalletError> {
        let signature = parse_signature_str(&signature)?;
        Ok(self
            .0
            .reconcile(ReconcileTarget::Signature {
                signature,
                last_valid_block_height,
                needs_indexing,
            })?
            .into())
    }

    pub fn cancel(&self, pending: &PreparedTransaction) -> Result<(), WalletError> {
        Ok(self.0.cancel(pending.0.id())?)
    }

    pub fn pending_transactions(&self) -> Vec<PendingTransaction> {
        self.0
            .pending_transactions()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn export_pending(&self) -> Vec<u8> {
        self.0.export_pending()
    }

    pub fn restore_pending(&self, journal: Vec<u8>) -> Result<Vec<String>, WalletError> {
        Ok(self
            .0
            .restore_pending(&journal)?
            .into_iter()
            .map(|id| id.to_string())
            .collect())
    }

    pub fn reconcile_pending_id(
        &self,
        pending_id: String,
    ) -> Result<TransactionOutcome, WalletError> {
        let id = parse_pending_id(&pending_id)?;
        Ok(self.0.reconcile(id)?.into())
    }

    pub fn reconcile_external_id(
        &self,
        pending_id: String,
        signature: String,
    ) -> Result<TransactionOutcome, WalletError> {
        let id = parse_pending_id(&pending_id)?;
        let signature = parse_signature_str(&signature)?;
        Ok(self
            .0
            .reconcile(ReconcileTarget::External { id, signature })?
            .into())
    }

    pub fn abandon(&self, pending_id: String) -> Result<Option<TransactionOutcome>, WalletError> {
        let id = parse_pending_id(&pending_id)?;
        Ok(self.0.abandon(id)?.map(Into::into))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wallet_keys_debug_redacts_secrets() {
        let keys = WalletKeys {
            owner: "11111111111111111111111111111111".to_string(),
            viewing_private_key: vec![0xaa; 32],
            viewing_public_key: vec![0xbb; 32],
            nullifier_private_key: vec![0xcc; 32],
            nullifier_public_key: vec![0xdd; 32],
            retired_viewing_private_keys: vec![vec![0xee; 32]],
        };
        let rendered = format!("{keys:?}");
        assert!(!rendered.contains("170")); // 0xaa
        assert!(!rendered.contains("204")); // 0xcc
        assert!(!rendered.contains("238")); // 0xee
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("<1 redacted>"));
    }
}
