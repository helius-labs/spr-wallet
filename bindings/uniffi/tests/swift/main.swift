// The generated Swift bindings, compiled and run against the library on this
// Mac (scripts/test-swift.sh): a transport written in Swift answers the
// wallet, calls are awaited, and failures are caught as `WalletError`.
// No network: the transport answers every request itself.

import CryptoKit
import Foundation

/// What an application implements over `URLSession`. This one is a Solana
/// RPC at slot 5 with no account at any address and an indexer with no
/// transactions, or it fails every request.
final class CannedTransport: SprTransport, @unchecked Sendable {
    private let fails: Bool
    private let lock = NSLock()
    private var asked: [String] = []
    private var height: UInt64 = 1
    /// What `getLatestBlockhash` answers.
    let blockhash = "11111111111111111111111111111111"

    init(fails: Bool = false) { self.fails = fails }

    var methods: [String] { lock.withLock { asked } }
    var blockHeight: UInt64 {
        get { lock.withLock { height } }
        set { lock.withLock { height = newValue } }
    }

    func send(request: TransportRequest) async throws -> TransportResponse {
        let call = (try? JSONSerialization.jsonObject(with: request.body)) as? [String: Any] ?? [:]
        let method = call["method"] as? String ?? ""
        lock.withLock { asked.append(method) }
        if fails { throw TransportError.Failed(reason: "connection refused", status: nil) }
        let result: Any
        if request.url.hasPrefix("https://indexer.example/"), method == "getUserRecords" {
            result = ["context": ["blockTime": 0, "slot": 5], "records": [NSNull()]]
        } else if request.url.hasPrefix("https://indexer.example/") {
            result = ["context": ["blockTime": 0, "slot": 5], "data": [Any](), "paginationToken": NSNull()]
        } else if method == "getSlot" {
            result = 5
        } else if method == "getSignaturesForAddress" {
            // No address has a transaction: one handed out is not on chain.
            result = [Any]()
        } else if method == "getBlockHeight" {
            result = blockHeight
        } else if method == "getLatestBlockhash" {
            // Any 32 bytes in base58.
            result = ["context": ["slot": 5], "value": ["blockhash": blockhash, "lastValidBlockHeight": 100]]
        } else {
            result = ["context": ["slot": 5], "value": NSNull()]
        }
        let answer: [String: Any] = ["jsonrpc": "2.0", "id": call["id"] ?? 0, "result": result]
        return TransportResponse(
            status: 200,
            headers: ["content-type": "application/json"],
            body: try JSONSerialization.data(withJSONObject: answer)
        )
    }
}

func base58(_ bytes: Data) -> String {
    let alphabet = Array("123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz")
    var digits: [UInt8] = []
    for byte in bytes {
        var carry = Int(byte)
        for index in digits.indices {
            carry += Int(digits[index]) << 8
            digits[index] = UInt8(carry % 58)
            carry /= 58
        }
        while carry > 0 {
            digits.append(UInt8(carry % 58))
            carry /= 58
        }
    }
    let zeros = bytes.prefix { $0 == 0 }.count
    return String(repeating: "1", count: zeros) + String(digits.reversed().map { alphabet[Int($0)] })
}

func check(_ condition: @autoclosure () -> Bool, _ what: String) {
    guard condition() else {
        FileHandle.standardError.write(Data("FAILED: \(what)\n".utf8))
        exit(1)
    }
    print("ok: \(what)")
}

// A loopback prover needs no signed policy. Nothing here reaches it.
let config = WalletConfig(
    rpcUrl: "https://rpc.example",
    indexerUrl: "https://indexer.example/v1/spr",
    proverUrl: "http://127.0.0.1:3001"
)

let signer = Curve25519.Signing.PrivateKey()
let account = base58(signer.publicKey.rawRepresentation)
let message = try derivationMessage(solanaPubkey: account)
let signature = try signer.signature(for: message)

check(sdkVersion().isEmpty == false, "the library answers a plain call")

let transport = CannedTransport()
let wallet = try await SprWallet.open(
    config: config,
    solanaPubkey: account,
    derivationSignature: signature,
    transport: transport
)
check(transport.methods.isEmpty, "opening a wallet asks nothing")

let status = try await wallet.registrationStatus()
check(status == .notRegistered, "a call reaches the chain through a Swift transport")
check(transport.methods == ["getAccountInfo"], "the transport saw the wallet's one request")

let scan = try await wallet.scan()
check(
    scan.balances.isEmpty && scan.activity.isEmpty && scan.unresolvedAssetIds.isEmpty,
    "an empty wallet reads as empty"
)
check(
    transport.methods.contains("getSlot") && transport.methods.contains("getShieldedTransactionsByTags"),
    "a scan asks the RPC for its slot and the indexer for the wallet's transactions"
)

async let first = wallet.registrationStatus()
async let second = wallet.registrationStatus()
let (firstStatus, secondStatus) = try await (first, second)
check(firstStatus == .notRegistered && secondStatus == .notRegistered, "two calls made at once both resolve")

do {
    let refused = try await SprWallet.open(
        config: config,
        solanaPubkey: account,
        derivationSignature: try signer.signature(for: Data("another message".utf8)),
        transport: transport
    )
    _ = refused
    check(false, "a signature of another message is refused")
} catch WalletError.InvalidDerivationSignature {
    check(true, "a signature of another message is refused, as WalletError")
}

do {
    _ = try derivationMessage(solanaPubkey: "not an address")
    check(false, "a malformed address is refused")
} catch WalletError.InvalidPubkey(let value) {
    check(value == "not an address", "a malformed address is refused, with the address")
}

let offline = try await SprWallet.open(
    config: config,
    solanaPubkey: account,
    derivationSignature: signature,
    transport: CannedTransport(fails: true)
)
do {
    _ = try await offline.scan()
    check(false, "a transport that throws fails the call")
} catch WalletError.Client(let reason) {
    check(reason.contains("connection refused"), "a transport that throws fails the call with its reason")
}

// A transaction comes back proved and unsigned: the application's signer
// signs the message as it is, and `submit` sends it.
guard let registration = try await wallet.prepareRegistration(enableMerging: true, feePayer: nil, priorityFeeLamports: nil) else {
    check(false, "an unregistered wallet has a registration to send")
    exit(1)
}
check(
    registration.operation() == .registration(enableMerging: true) && registration.signers() == [account],
    "an unregistered wallet's registration is signed by its account"
)
check(registration.lastValidBlockHeight() == 100, "a transaction says the last block height it can land at")
let registrationMessage = registration.message()
do {
    _ = try await wallet.signedTransaction(
        pending: registration,
        signatures: [TransactionSignature(signer: account, signature: try signer.signature(for: Data("other".utf8)))]
    )
    check(false, "a signature of other bytes is refused")
} catch WalletError.SignatureInvalid {
    check(true, "a signature of other bytes is refused, as WalletError")
}
do {
    _ = try await wallet.submit(pending: registration, signatures: [Data(repeating: 7, count: 64)])
    check(false, "a signature that does not verify is not sent")
} catch WalletError.SignatureInvalid {
    check(transport.methods.contains("sendTransaction") == false, "a signature that does not verify is not sent")
}
let signedRegistration = try await wallet.signedTransaction(
    pending: registration,
    signatures: [
        TransactionSignature(signer: account, signature: try signer.signature(for: registrationMessage))
    ]
)
check(
    signedRegistration.count == registrationMessage.count + 64,
    "the signed transaction holds a slot for its signer"
)

let deposit = try await wallet.prepareDeposit(
    deposits: [DepositAmount(mint: nil, amount: 1_000)],
    depositor: nil,
    feePayer: nil,
    priorityFeeLamports: nil
)
check(
    deposit.operation()
        == .deposit(
            depositor: account,
            deposits: [DepositAmount(mint: nil, amount: 1_000)],
            createdSplInterfaces: []
        ),
    "a prepared transaction says what it does"
)
try await wallet.cancel(pending: deposit)
do {
    try await wallet.cancel(pending: deposit)
    check(false, "cancelling twice is refused")
} catch WalletError.UnknownPendingTransaction {
    check(true, "cancelling twice is refused, as WalletError")
}

// Another account's public funds with a sponsor paying: those two sign, and
// the wallet's own account is not asked.
let depositor = "SysvarRent111111111111111111111111111111111"
let sponsor = "SysvarC1ock11111111111111111111111111111111"
let funded = try await wallet.prepareDeposit(
    deposits: [DepositAmount(mint: nil, amount: 500)],
    depositor: depositor,
    feePayer: sponsor,
    priorityFeeLamports: nil
)
check(
    funded.feePayer() == sponsor && funded.signers() == [sponsor, depositor],
    "a deposit from another account is signed by it and by the fee payer"
)
try await wallet.cancel(pending: funded)
let depositInstructions = try await wallet.depositInstructions(
    deposits: [DepositAmount(mint: nil, amount: 500)],
    depositor: depositor
)
check(
    depositInstructions.instructions.count == 1
        && depositInstructions.instructions[0].accounts.filter { $0.isSigner }.map { $0.pubkey } == [depositor],
    "a deposit's instructions come with no message, for the depositor to sign"
)
do {
    _ = try await wallet.prepareDeposit(
        deposits: [DepositAmount(mint: nil, amount: 1), DepositAmount(mint: nil, amount: 2)],
        depositor: nil,
        feePayer: nil,
        priorityFeeLamports: nil
    )
    check(false, "an asset named twice is refused")
} catch WalletError.DuplicateDepositAsset(let mint) {
    check(mint == nil, "an asset named twice is refused, as WalletError")
}

let stranger = base58(Curve25519.Signing.PrivateKey().publicKey.rawRepresentation)
do {
    _ = try await wallet.prepareSpend(
        payments: [.private(recipient: stranger, amount: 1)],
        mint: nil,
        feePayer: nil,
        priorityFeeLamports: nil
    )
    check(false, "an unregistered recipient is refused")
} catch WalletError.RecipientNotRegistered(let recipient) {
    check(recipient == stranger, "an unregistered recipient is refused before anything is proved")
}

// A shielded address is paid as given, without the registry: the spend gets
// as far as this wallet's own balance, which is empty.
do {
    _ = try await wallet.prepareSpend(
        payments: [.shielded(recipient: wallet.shieldedAddress(), amount: 1)],
        mint: nil,
        feePayer: nil,
        priorityFeeLamports: nil
    )
    check(false, "an empty wallet pays nobody")
} catch WalletError.InsufficientPrivateBalance(let requested, let available) {
    check(requested == 1 && available == 0, "a shielded address is a recipient the registry is not asked about")
}
do {
    _ = try await wallet.prepareSpend(
        payments: [.shielded(recipient: stranger, amount: 1)],
        mint: nil,
        feePayer: nil,
        priorityFeeLamports: nil
    )
    check(false, "a Solana address is not a shielded address")
} catch WalletError.InvalidShieldedAddress(let value) {
    check(value == stranger, "a malformed shielded address is refused, with the address")
}

// An address the application was handed is checked against the registry
// before it is paid. Nobody registered this one.
let handed = try await wallet.checkShieldedAddress(address: wallet.shieldedAddress())
check(handed == .notRegistered, "a handed shielded address is checked against the registry")
do {
    _ = try await wallet.checkShieldedAddress(address: stranger)
    check(false, "a Solana address cannot be checked as a shielded address")
} catch WalletError.InvalidShieldedAddress(let value) {
    check(value == stranger, "a malformed shielded address is not checked")
}

let saved = try await wallet.exportKeys()
check(saved.owner == account, "exported keys record their owner")
let reopened = try await SprWallet.openWithKeys(
    config: config,
    solanaPubkey: account,
    keys: saved,
    transport: transport
)
check(wallet.shieldedAddress() == reopened.shieldedAddress(), "the exported keys open the same wallet")

// A scan leaves a checkpoint the application keeps: handed to the same
// account opened again, its next scan starts from there.
_ = try await wallet.scan()
guard let kept = try await wallet.exportCheckpoint() else {
    check(false, "a scan leaves a checkpoint to keep")
    exit(1)
}
check(kept.through == 5 && kept.transactions == 0, "a checkpoint says how far it reads and how much it holds")
let taken = try await reopened.restoreCheckpoint(checkpoint: kept.bytes)
check(taken, "the same account opened again takes the checkpoint")
do {
    _ = try await reopened.restoreCheckpoint(checkpoint: Data([1, 2, 3]))
    check(false, "bytes that are no checkpoint are refused")
} catch WalletError.InvalidScanCheckpoint {
    check(true, "bytes that are no checkpoint are refused, as WalletError")
}

do {
    _ = try await SprWallet.openWithKeys(
        config: config,
        solanaPubkey: stranger,
        keys: saved,
        transport: transport
    )
    check(false, "exported keys cannot open another owner's wallet")
} catch WalletError.InvalidWalletKeys {
    check(true, "exported keys cannot open another owner's wallet, as WalletError")
}

guard let sponsored = try await wallet.prepareRegistration(enableMerging: false, feePayer: stranger, priorityFeeLamports: nil) else {
    check(false, "sponsored registration prepared")
    exit(1)
}
_ = try await wallet.signedTransaction(
    pending: sponsored,
    signatures: [TransactionSignature(signer: account, signature: try signer.signature(for: sponsored.message()))]
)
let journal = try await wallet.exportPending()
check(!journal.isEmpty, "pending journal exports active entries")
let restoredIds = try await reopened.restorePending(journal: journal)
check(restoredIds.count == 2, "pending journal restores into reopened wallet")
do {
    _ = try await reopened.abandon(pendingId: restoredIds[1])
    check(false, "abandon refuses an unexpired external transaction")
} catch WalletError.PendingNotExpired {
    check(true, "abandon refuses an unexpired external transaction, as WalletError")
}
transport.blockHeight = 101
let abandoned = try await reopened.abandon(pendingId: restoredIds[1])
check(abandoned == nil, "abandon releases an expired external transaction")

await wallet.discard()
do {
    _ = try await wallet.scan()
    check(false, "a closed wallet refuses")
} catch WalletError.WalletClosed {
    check(true, "a closed wallet refuses, as WalletError")
}

print("swift bindings: all checks passed")
