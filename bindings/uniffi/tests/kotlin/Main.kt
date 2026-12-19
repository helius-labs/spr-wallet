// The generated Kotlin bindings, compiled and run on the JVM against the
// library on this machine (scripts/test-kotlin.sh): a transport written in
// Kotlin answers the wallet, calls are suspended, and failures are caught as
// `WalletException`. No network: the transport answers every request itself.

import dev.helius.spr.DepositAmount
import dev.helius.spr.Operation
import dev.helius.spr.Payment
import dev.helius.spr.RegisteredAddress
import dev.helius.spr.RegistrationStatus
import dev.helius.spr.SprTransport
import dev.helius.spr.SprWallet
import dev.helius.spr.TransactionSignature
import dev.helius.spr.TransportException
import dev.helius.spr.TransportRequest
import dev.helius.spr.TransportResponse
import dev.helius.spr.WalletConfig
import dev.helius.spr.WalletException
import dev.helius.spr.derivationMessage
import dev.helius.spr.sdkVersion
import java.math.BigInteger
import java.security.KeyPair
import java.security.KeyPairGenerator
import java.security.Signature
import java.util.Collections
import kotlin.system.exitProcess
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking

/**
 * What an application implements over OkHttp. This one is a Solana RPC at
 * slot 5 with no account at any address and an indexer with no transactions,
 * or it fails every request.
 */
class CannedTransport(private val fails: Boolean = false) : SprTransport {
    val methods: MutableList<String> = Collections.synchronizedList(mutableListOf())
    @Volatile var blockHeight: Long = 1L

    override suspend fun send(request: TransportRequest): TransportResponse {
        val call = String(request.body)
        val method = Regex("\"method\":\"([^\"]+)\"").find(call)?.groupValues?.get(1) ?: ""
        methods += method
        if (fails) throw TransportException.Failed("connection refused", null)
        val id = Regex("\"id\":(\"[^\"]*\"|\\d+)").find(call)?.groupValues?.get(1) ?: "0"
        val result = when {
            request.url.startsWith("https://indexer.example/") && method == "getUserRecords" ->
                """{"context":{"blockTime":0,"slot":5},"records":[null]}"""
            request.url.startsWith("https://indexer.example/") ->
                """{"context":{"blockTime":0,"slot":5},"data":[],"paginationToken":null}"""
            method == "getSlot" -> "5"
            // No address has a transaction: one handed out is not on chain.
            method == "getSignaturesForAddress" -> "[]"
            method == "getBlockHeight" -> blockHeight.toString()
            // Any 32 bytes in base58.
            method == "getLatestBlockhash" ->
                """{"context":{"slot":5},"value":{"blockhash":"11111111111111111111111111111111","lastValidBlockHeight":100}}"""
            else -> """{"context":{"slot":5},"value":null}"""
        }
        return TransportResponse(
            status = 200u,
            headers = mapOf("content-type" to "application/json"),
            body = """{"jsonrpc":"2.0","id":$id,"result":$result}""".toByteArray(),
        )
    }
}

fun base58(bytes: ByteArray): String {
    val alphabet = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
    var value = BigInteger(1, bytes)
    val text = StringBuilder()
    val base = BigInteger.valueOf(58)
    while (value.signum() > 0) {
        val (quotient, remainder) = value.divideAndRemainder(base)
        text.append(alphabet[remainder.toInt()])
        value = quotient
    }
    repeat(bytes.takeWhile { it == 0.toByte() }.size) { text.append('1') }
    return text.reverse().toString()
}

fun sign(keys: KeyPair, message: ByteArray): ByteArray =
    Signature.getInstance("Ed25519").run {
        initSign(keys.private)
        update(message)
        sign()
    }

fun check(condition: Boolean, what: String) {
    if (!condition) {
        System.err.println("FAILED: $what")
        exitProcess(1)
    }
    println("ok: $what")
}

fun main() = runBlocking {
    // A loopback prover needs no signed policy. Nothing here reaches it.
    val config = WalletConfig(
        rpcUrl = "https://rpc.example",
        indexerUrl = "https://indexer.example/v1/spr",
        proverUrl = "http://127.0.0.1:3001",
    )

    val keys = KeyPairGenerator.getInstance("Ed25519").generateKeyPair()
    // The last 32 bytes of the encoded key are the raw Ed25519 public key.
    val account = base58(keys.public.encoded.takeLast(32).toByteArray())
    val signature = sign(keys, derivationMessage(account))

    check(sdkVersion().isNotEmpty(), "the library answers a plain call")

    val transport = CannedTransport()
    val wallet = SprWallet.open(config, account, signature, transport)
    check(transport.methods.isEmpty(), "opening a wallet asks nothing")

    check(
        wallet.registrationStatus() == RegistrationStatus.NotRegistered,
        "a call reaches the chain through a Kotlin transport",
    )
    check(transport.methods == listOf("getAccountInfo"), "the transport saw the wallet's one request")

    val scan = wallet.scan()
    check(
        scan.balances.isEmpty() && scan.activity.isEmpty() && scan.unresolvedAssetIds.isEmpty(),
        "an empty wallet reads as empty",
    )
    check(
        "getSlot" in transport.methods && "getShieldedTransactionsByTags" in transport.methods,
        "a scan asks the RPC for its slot and the indexer for the wallet's transactions",
    )

    val first = async { wallet.registrationStatus() }
    val second = async { wallet.registrationStatus() }
    check(
        first.await() == RegistrationStatus.NotRegistered &&
            second.await() == RegistrationStatus.NotRegistered,
        "two calls made at once both resolve",
    )

    try {
        SprWallet.open(config, account, sign(keys, "another message".toByteArray()), transport)
        check(false, "a signature of another message is refused")
    } catch (failure: WalletException.InvalidDerivationSignature) {
        check(true, "a signature of another message is refused, as WalletException")
    }

    try {
        derivationMessage("not an address")
        check(false, "a malformed address is refused")
    } catch (failure: WalletException.InvalidPubkey) {
        check(failure.value == "not an address", "a malformed address is refused, with the address")
    }

    // A transaction comes back proved and unsigned: the application's signer
    // signs the message as it is, and `submit` sends it.
    val registration = wallet.prepareRegistration(true, null, null)
    if (registration == null) {
        check(false, "an unregistered wallet has a registration to send")
        return@runBlocking
    }
    check(
        registration.operation() == Operation.Registration(enableMerging = true) &&
            registration.signers() == listOf(account),
        "an unregistered wallet's registration is signed by its account",
    )
    check(
        registration.lastValidBlockHeight() == 100uL,
        "a transaction says the last block height it can land at",
    )
    val registrationMessage = registration.message()
    try {
        wallet.signedTransaction(
            registration,
            listOf(TransactionSignature(signer = account, signature = sign(keys, "other".toByteArray()))),
        )
        check(false, "a signature of other bytes is refused")
    } catch (failure: WalletException.SignatureInvalid) {
        check(true, "a signature of other bytes is refused, as WalletException")
    }
    try {
        wallet.submit(registration, listOf(ByteArray(64) { 7 }))
        check(false, "a signature that does not verify is not sent")
    } catch (failure: WalletException.SignatureInvalid) {
        check("sendTransaction" !in transport.methods, "a signature that does not verify is not sent")
    }
    val signedRegistration = wallet.signedTransaction(
        registration,
        listOf(TransactionSignature(signer = account, signature = sign(keys, registrationMessage))),
    )
    check(
        signedRegistration.size == registrationMessage.size + 64,
        "the signed transaction holds a slot for its signer",
    )

    val deposit = wallet.prepareDeposit(listOf(DepositAmount(null, 1_000uL)), null, null, null)
    check(
        deposit.operation() ==
            Operation.Deposit(
                depositor = account,
                deposits = listOf(DepositAmount(null, 1_000uL)),
                createdSplInterfaces = emptyList(),
            ),
        "a prepared transaction says what it does",
    )
    wallet.cancel(deposit)
    try {
        wallet.cancel(deposit)
        check(false, "cancelling twice is refused")
    } catch (failure: WalletException.UnknownPendingTransaction) {
        check(true, "cancelling twice is refused, as WalletException")
    }

    // Another account's public funds with a sponsor paying: those two sign,
    // and the wallet's own account is not asked.
    val depositor = "SysvarRent111111111111111111111111111111111"
    val sponsor = "SysvarC1ock11111111111111111111111111111111"
    val funded = wallet.prepareDeposit(listOf(DepositAmount(null, 500uL)), depositor, sponsor, null)
    check(
        funded.feePayer() == sponsor && funded.signers() == listOf(sponsor, depositor),
        "a deposit from another account is signed by it and by the fee payer",
    )
    wallet.cancel(funded)
    val depositInstructions = wallet.depositInstructions(listOf(DepositAmount(null, 500uL)), depositor)
    check(
        depositInstructions.instructions.size == 1 &&
            depositInstructions.instructions[0].accounts.filter { it.isSigner }.map { it.pubkey } ==
            listOf(depositor),
        "a deposit's instructions come with no message, for the depositor to sign",
    )
    try {
        wallet.prepareDeposit(listOf(DepositAmount(null, 1uL), DepositAmount(null, 2uL)), null, null, null)
        check(false, "an asset named twice is refused")
    } catch (failure: WalletException.DuplicateDepositAsset) {
        check(failure.mint == null, "an asset named twice is refused, as WalletException")
    }

    val strangerKeys = KeyPairGenerator.getInstance("Ed25519").generateKeyPair()
    val stranger = base58(strangerKeys.public.encoded.takeLast(32).toByteArray())
    try {
        wallet.prepareSpend(listOf(Payment.Private(stranger, 1uL)), null, null, null)
        check(false, "an unregistered recipient is refused")
    } catch (failure: WalletException.RecipientNotRegistered) {
        check(failure.recipient == stranger, "an unregistered recipient is refused before anything is proved")
    }

    // A shielded address is paid as given, without the registry: the spend
    // gets as far as this wallet's own balance, which is empty.
    try {
        wallet.prepareSpend(listOf(Payment.Shielded(wallet.shieldedAddress(), 1uL)), null, null, null)
        check(false, "an empty wallet pays nobody")
    } catch (failure: WalletException.InsufficientPrivateBalance) {
        check(
            failure.requested == 1uL && failure.available == 0uL,
            "a shielded address is a recipient the registry is not asked about",
        )
    }
    try {
        wallet.prepareSpend(listOf(Payment.Shielded(stranger, 1uL)), null, null, null)
        check(false, "a Solana address is not a shielded address")
    } catch (failure: WalletException.InvalidShieldedAddress) {
        check(failure.value == stranger, "a malformed shielded address is refused, with the address")
    }

    // An address the application was handed is checked against the registry
    // before it is paid. Nobody registered this one.
    check(
        wallet.checkShieldedAddress(wallet.shieldedAddress()) == RegisteredAddress.NotRegistered,
        "a handed shielded address is checked against the registry",
    )
    try {
        wallet.checkShieldedAddress(stranger)
        check(false, "a Solana address cannot be checked as a shielded address")
    } catch (failure: WalletException.InvalidShieldedAddress) {
        check(failure.value == stranger, "a malformed shielded address is not checked")
    }

    val offline = SprWallet.open(config, account, signature, CannedTransport(fails = true))
    try {
        offline.scan()
        check(false, "a transport that throws fails the call")
    } catch (failure: WalletException.Client) {
        check(
            "connection refused" in failure.reason,
            "a transport that throws fails the call with its reason",
        )
    }

    val saved = wallet.exportKeys()
    check(saved.owner == account, "exported keys record their owner")
    val reopened = SprWallet.openWithKeys(config, account, saved, transport)
    check(
        wallet.shieldedAddress() == reopened.shieldedAddress(),
        "the exported keys open the same wallet",
    )

    // A scan leaves a checkpoint the application keeps: handed to the same
    // account opened again, its next scan starts from there.
    wallet.scan()
    val kept = wallet.exportCheckpoint()
    if (kept == null) {
        check(false, "a scan leaves a checkpoint to keep")
        return@runBlocking
    }
    check(
        kept.through == 5uL && kept.transactions == 0uL,
        "a checkpoint says how far it reads and how much it holds",
    )
    check(
        reopened.restoreCheckpoint(kept.bytes),
        "the same account opened again takes the checkpoint",
    )
    try {
        reopened.restoreCheckpoint(byteArrayOf(1, 2, 3))
        check(false, "bytes that are no checkpoint are refused")
    } catch (failure: WalletException.InvalidScanCheckpoint) {
        check(true, "bytes that are no checkpoint are refused, as WalletException")
    }

    try {
        SprWallet.openWithKeys(config, stranger, saved, transport)
        check(false, "exported keys cannot open another owner's wallet")
    } catch (failure: WalletException.InvalidWalletKeys) {
        check(true, "exported keys cannot open another owner's wallet, as WalletException")
    }

    val sponsored = wallet.prepareRegistration(false, stranger, null)
    if (sponsored == null) {
        check(false, "sponsored registration prepared")
        return@runBlocking
    }
    wallet.signedTransaction(
        sponsored,
        listOf(TransactionSignature(signer = account, signature = sign(keys, sponsored.message()))),
    )
    val journal = wallet.exportPending()
    check(journal.isNotEmpty(), "pending journal exports active entries")
    val restoredIds = reopened.restorePending(journal)
    check(restoredIds.size == 2, "pending journal restores into reopened wallet")
    try {
        reopened.abandon(restoredIds[1])
        check(false, "abandon refuses an unexpired external transaction")
    } catch (failure: WalletException.PendingNotExpired) {
        check(true, "abandon refuses an unexpired external transaction, as WalletException")
    }
    transport.blockHeight = 101L
    check(
        reopened.abandon(restoredIds[1]) == null,
        "abandon releases an expired external transaction",
    )

    wallet.discard()
    try {
        wallet.scan()
        check(false, "a closed wallet refuses")
    } catch (failure: WalletException.WalletClosed) {
        check(true, "a closed wallet refuses, as WalletException")
    }

    println("kotlin bindings: all checks passed")
}
