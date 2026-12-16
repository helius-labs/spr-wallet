// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'error.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$WalletError {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError()';
}


}

/// @nodoc
class $WalletErrorCopyWith<$Res>  {
$WalletErrorCopyWith(WalletError _, $Res Function(WalletError) __);
}


/// Adds pattern-matching-related methods to [WalletError].
extension WalletErrorPatterns on WalletError {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( WalletError_InsufficientPrivateBalance value)?  insufficientPrivateBalance,TResult Function( WalletError_MergeRequired value)?  mergeRequired,TResult Function( WalletError_TooManyInputTrees value)?  tooManyInputTrees,TResult Function( WalletError_AmountZero value)?  amountZero,TResult Function( WalletError_NoPayments value)?  noPayments,TResult Function( WalletError_NothingToMerge value)?  nothingToMerge,TResult Function( WalletError_MergingDisabled value)?  mergingDisabled,TResult Function( WalletError_IndexerBehind value)?  indexerBehind,TResult Function( WalletError_UtxosAlreadySpent value)?  utxosAlreadySpent,TResult Function( WalletError_UtxosReserved value)?  utxosReserved,TResult Function( WalletError_RecipientNotRegistered value)?  recipientNotRegistered,TResult Function( WalletError_RecipientKeysMismatch value)?  recipientKeysMismatch,TResult Function( WalletError_RegistrationConflict value)?  registrationConflict,TResult Function( WalletError_AssetNotSupported value)?  assetNotSupported,TResult Function( WalletError_InvalidPubkey value)?  invalidPubkey,TResult Function( WalletError_InvalidMaxSpendInputs value)?  invalidMaxSpendInputs,TResult Function( WalletError_InvalidDerivationSignature value)?  invalidDerivationSignature,TResult Function( WalletError_InvalidWalletKeys value)?  invalidWalletKeys,TResult Function( WalletError_SignatureInvalid value)?  signatureInvalid,TResult Function( WalletError_SignatureCountMismatch value)?  signatureCountMismatch,TResult Function( WalletError_UnknownPendingTransaction value)?  unknownPendingTransaction,TResult Function( WalletError_InvalidPendingState value)?  invalidPendingState,TResult Function( WalletError_InvalidPendingJournal value)?  invalidPendingJournal,TResult Function( WalletError_PendingNotExpired value)?  pendingNotExpired,TResult Function( WalletError_ProverPolicyMissing value)?  proverPolicyMissing,TResult Function( WalletError_ProofMalformed value)?  proofMalformed,TResult Function( WalletError_ProofInvalid value)?  proofInvalid,TResult Function( WalletError_TransactionTooLarge value)?  transactionTooLarge,TResult Function( WalletError_WalletClosed value)?  walletClosed,TResult Function( WalletError_Client value)?  client,required TResult orElse(),}){
final _that = this;
switch (_that) {
case WalletError_InsufficientPrivateBalance() when insufficientPrivateBalance != null:
return insufficientPrivateBalance(_that);case WalletError_MergeRequired() when mergeRequired != null:
return mergeRequired(_that);case WalletError_TooManyInputTrees() when tooManyInputTrees != null:
return tooManyInputTrees(_that);case WalletError_AmountZero() when amountZero != null:
return amountZero(_that);case WalletError_NoPayments() when noPayments != null:
return noPayments(_that);case WalletError_NothingToMerge() when nothingToMerge != null:
return nothingToMerge(_that);case WalletError_MergingDisabled() when mergingDisabled != null:
return mergingDisabled(_that);case WalletError_IndexerBehind() when indexerBehind != null:
return indexerBehind(_that);case WalletError_UtxosAlreadySpent() when utxosAlreadySpent != null:
return utxosAlreadySpent(_that);case WalletError_UtxosReserved() when utxosReserved != null:
return utxosReserved(_that);case WalletError_RecipientNotRegistered() when recipientNotRegistered != null:
return recipientNotRegistered(_that);case WalletError_RecipientKeysMismatch() when recipientKeysMismatch != null:
return recipientKeysMismatch(_that);case WalletError_RegistrationConflict() when registrationConflict != null:
return registrationConflict(_that);case WalletError_AssetNotSupported() when assetNotSupported != null:
return assetNotSupported(_that);case WalletError_InvalidPubkey() when invalidPubkey != null:
return invalidPubkey(_that);case WalletError_InvalidMaxSpendInputs() when invalidMaxSpendInputs != null:
return invalidMaxSpendInputs(_that);case WalletError_InvalidDerivationSignature() when invalidDerivationSignature != null:
return invalidDerivationSignature(_that);case WalletError_InvalidWalletKeys() when invalidWalletKeys != null:
return invalidWalletKeys(_that);case WalletError_SignatureInvalid() when signatureInvalid != null:
return signatureInvalid(_that);case WalletError_SignatureCountMismatch() when signatureCountMismatch != null:
return signatureCountMismatch(_that);case WalletError_UnknownPendingTransaction() when unknownPendingTransaction != null:
return unknownPendingTransaction(_that);case WalletError_InvalidPendingState() when invalidPendingState != null:
return invalidPendingState(_that);case WalletError_InvalidPendingJournal() when invalidPendingJournal != null:
return invalidPendingJournal(_that);case WalletError_PendingNotExpired() when pendingNotExpired != null:
return pendingNotExpired(_that);case WalletError_ProverPolicyMissing() when proverPolicyMissing != null:
return proverPolicyMissing(_that);case WalletError_ProofMalformed() when proofMalformed != null:
return proofMalformed(_that);case WalletError_ProofInvalid() when proofInvalid != null:
return proofInvalid(_that);case WalletError_TransactionTooLarge() when transactionTooLarge != null:
return transactionTooLarge(_that);case WalletError_WalletClosed() when walletClosed != null:
return walletClosed(_that);case WalletError_Client() when client != null:
return client(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( WalletError_InsufficientPrivateBalance value)  insufficientPrivateBalance,required TResult Function( WalletError_MergeRequired value)  mergeRequired,required TResult Function( WalletError_TooManyInputTrees value)  tooManyInputTrees,required TResult Function( WalletError_AmountZero value)  amountZero,required TResult Function( WalletError_NoPayments value)  noPayments,required TResult Function( WalletError_NothingToMerge value)  nothingToMerge,required TResult Function( WalletError_MergingDisabled value)  mergingDisabled,required TResult Function( WalletError_IndexerBehind value)  indexerBehind,required TResult Function( WalletError_UtxosAlreadySpent value)  utxosAlreadySpent,required TResult Function( WalletError_UtxosReserved value)  utxosReserved,required TResult Function( WalletError_RecipientNotRegistered value)  recipientNotRegistered,required TResult Function( WalletError_RecipientKeysMismatch value)  recipientKeysMismatch,required TResult Function( WalletError_RegistrationConflict value)  registrationConflict,required TResult Function( WalletError_AssetNotSupported value)  assetNotSupported,required TResult Function( WalletError_InvalidPubkey value)  invalidPubkey,required TResult Function( WalletError_InvalidMaxSpendInputs value)  invalidMaxSpendInputs,required TResult Function( WalletError_InvalidDerivationSignature value)  invalidDerivationSignature,required TResult Function( WalletError_InvalidWalletKeys value)  invalidWalletKeys,required TResult Function( WalletError_SignatureInvalid value)  signatureInvalid,required TResult Function( WalletError_SignatureCountMismatch value)  signatureCountMismatch,required TResult Function( WalletError_UnknownPendingTransaction value)  unknownPendingTransaction,required TResult Function( WalletError_InvalidPendingState value)  invalidPendingState,required TResult Function( WalletError_InvalidPendingJournal value)  invalidPendingJournal,required TResult Function( WalletError_PendingNotExpired value)  pendingNotExpired,required TResult Function( WalletError_ProverPolicyMissing value)  proverPolicyMissing,required TResult Function( WalletError_ProofMalformed value)  proofMalformed,required TResult Function( WalletError_ProofInvalid value)  proofInvalid,required TResult Function( WalletError_TransactionTooLarge value)  transactionTooLarge,required TResult Function( WalletError_WalletClosed value)  walletClosed,required TResult Function( WalletError_Client value)  client,}){
final _that = this;
switch (_that) {
case WalletError_InsufficientPrivateBalance():
return insufficientPrivateBalance(_that);case WalletError_MergeRequired():
return mergeRequired(_that);case WalletError_TooManyInputTrees():
return tooManyInputTrees(_that);case WalletError_AmountZero():
return amountZero(_that);case WalletError_NoPayments():
return noPayments(_that);case WalletError_NothingToMerge():
return nothingToMerge(_that);case WalletError_MergingDisabled():
return mergingDisabled(_that);case WalletError_IndexerBehind():
return indexerBehind(_that);case WalletError_UtxosAlreadySpent():
return utxosAlreadySpent(_that);case WalletError_UtxosReserved():
return utxosReserved(_that);case WalletError_RecipientNotRegistered():
return recipientNotRegistered(_that);case WalletError_RecipientKeysMismatch():
return recipientKeysMismatch(_that);case WalletError_RegistrationConflict():
return registrationConflict(_that);case WalletError_AssetNotSupported():
return assetNotSupported(_that);case WalletError_InvalidPubkey():
return invalidPubkey(_that);case WalletError_InvalidMaxSpendInputs():
return invalidMaxSpendInputs(_that);case WalletError_InvalidDerivationSignature():
return invalidDerivationSignature(_that);case WalletError_InvalidWalletKeys():
return invalidWalletKeys(_that);case WalletError_SignatureInvalid():
return signatureInvalid(_that);case WalletError_SignatureCountMismatch():
return signatureCountMismatch(_that);case WalletError_UnknownPendingTransaction():
return unknownPendingTransaction(_that);case WalletError_InvalidPendingState():
return invalidPendingState(_that);case WalletError_InvalidPendingJournal():
return invalidPendingJournal(_that);case WalletError_PendingNotExpired():
return pendingNotExpired(_that);case WalletError_ProverPolicyMissing():
return proverPolicyMissing(_that);case WalletError_ProofMalformed():
return proofMalformed(_that);case WalletError_ProofInvalid():
return proofInvalid(_that);case WalletError_TransactionTooLarge():
return transactionTooLarge(_that);case WalletError_WalletClosed():
return walletClosed(_that);case WalletError_Client():
return client(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( WalletError_InsufficientPrivateBalance value)?  insufficientPrivateBalance,TResult? Function( WalletError_MergeRequired value)?  mergeRequired,TResult? Function( WalletError_TooManyInputTrees value)?  tooManyInputTrees,TResult? Function( WalletError_AmountZero value)?  amountZero,TResult? Function( WalletError_NoPayments value)?  noPayments,TResult? Function( WalletError_NothingToMerge value)?  nothingToMerge,TResult? Function( WalletError_MergingDisabled value)?  mergingDisabled,TResult? Function( WalletError_IndexerBehind value)?  indexerBehind,TResult? Function( WalletError_UtxosAlreadySpent value)?  utxosAlreadySpent,TResult? Function( WalletError_UtxosReserved value)?  utxosReserved,TResult? Function( WalletError_RecipientNotRegistered value)?  recipientNotRegistered,TResult? Function( WalletError_RecipientKeysMismatch value)?  recipientKeysMismatch,TResult? Function( WalletError_RegistrationConflict value)?  registrationConflict,TResult? Function( WalletError_AssetNotSupported value)?  assetNotSupported,TResult? Function( WalletError_InvalidPubkey value)?  invalidPubkey,TResult? Function( WalletError_InvalidMaxSpendInputs value)?  invalidMaxSpendInputs,TResult? Function( WalletError_InvalidDerivationSignature value)?  invalidDerivationSignature,TResult? Function( WalletError_InvalidWalletKeys value)?  invalidWalletKeys,TResult? Function( WalletError_SignatureInvalid value)?  signatureInvalid,TResult? Function( WalletError_SignatureCountMismatch value)?  signatureCountMismatch,TResult? Function( WalletError_UnknownPendingTransaction value)?  unknownPendingTransaction,TResult? Function( WalletError_InvalidPendingState value)?  invalidPendingState,TResult? Function( WalletError_InvalidPendingJournal value)?  invalidPendingJournal,TResult? Function( WalletError_PendingNotExpired value)?  pendingNotExpired,TResult? Function( WalletError_ProverPolicyMissing value)?  proverPolicyMissing,TResult? Function( WalletError_ProofMalformed value)?  proofMalformed,TResult? Function( WalletError_ProofInvalid value)?  proofInvalid,TResult? Function( WalletError_TransactionTooLarge value)?  transactionTooLarge,TResult? Function( WalletError_WalletClosed value)?  walletClosed,TResult? Function( WalletError_Client value)?  client,}){
final _that = this;
switch (_that) {
case WalletError_InsufficientPrivateBalance() when insufficientPrivateBalance != null:
return insufficientPrivateBalance(_that);case WalletError_MergeRequired() when mergeRequired != null:
return mergeRequired(_that);case WalletError_TooManyInputTrees() when tooManyInputTrees != null:
return tooManyInputTrees(_that);case WalletError_AmountZero() when amountZero != null:
return amountZero(_that);case WalletError_NoPayments() when noPayments != null:
return noPayments(_that);case WalletError_NothingToMerge() when nothingToMerge != null:
return nothingToMerge(_that);case WalletError_MergingDisabled() when mergingDisabled != null:
return mergingDisabled(_that);case WalletError_IndexerBehind() when indexerBehind != null:
return indexerBehind(_that);case WalletError_UtxosAlreadySpent() when utxosAlreadySpent != null:
return utxosAlreadySpent(_that);case WalletError_UtxosReserved() when utxosReserved != null:
return utxosReserved(_that);case WalletError_RecipientNotRegistered() when recipientNotRegistered != null:
return recipientNotRegistered(_that);case WalletError_RecipientKeysMismatch() when recipientKeysMismatch != null:
return recipientKeysMismatch(_that);case WalletError_RegistrationConflict() when registrationConflict != null:
return registrationConflict(_that);case WalletError_AssetNotSupported() when assetNotSupported != null:
return assetNotSupported(_that);case WalletError_InvalidPubkey() when invalidPubkey != null:
return invalidPubkey(_that);case WalletError_InvalidMaxSpendInputs() when invalidMaxSpendInputs != null:
return invalidMaxSpendInputs(_that);case WalletError_InvalidDerivationSignature() when invalidDerivationSignature != null:
return invalidDerivationSignature(_that);case WalletError_InvalidWalletKeys() when invalidWalletKeys != null:
return invalidWalletKeys(_that);case WalletError_SignatureInvalid() when signatureInvalid != null:
return signatureInvalid(_that);case WalletError_SignatureCountMismatch() when signatureCountMismatch != null:
return signatureCountMismatch(_that);case WalletError_UnknownPendingTransaction() when unknownPendingTransaction != null:
return unknownPendingTransaction(_that);case WalletError_InvalidPendingState() when invalidPendingState != null:
return invalidPendingState(_that);case WalletError_InvalidPendingJournal() when invalidPendingJournal != null:
return invalidPendingJournal(_that);case WalletError_PendingNotExpired() when pendingNotExpired != null:
return pendingNotExpired(_that);case WalletError_ProverPolicyMissing() when proverPolicyMissing != null:
return proverPolicyMissing(_that);case WalletError_ProofMalformed() when proofMalformed != null:
return proofMalformed(_that);case WalletError_ProofInvalid() when proofInvalid != null:
return proofInvalid(_that);case WalletError_TransactionTooLarge() when transactionTooLarge != null:
return transactionTooLarge(_that);case WalletError_WalletClosed() when walletClosed != null:
return walletClosed(_that);case WalletError_Client() when client != null:
return client(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( BigInt requested,  BigInt available)?  insufficientPrivateBalance,TResult Function( BigInt amount,  BigInt maxInputs)?  mergeRequired,TResult Function( BigInt trees,  BigInt maxTrees)?  tooManyInputTrees,TResult Function()?  amountZero,TResult Function()?  noPayments,TResult Function( String? mint)?  nothingToMerge,TResult Function()?  mergingDisabled,TResult Function( BigInt indexerSlot,  BigInt rpcSlot)?  indexerBehind,TResult Function()?  utxosAlreadySpent,TResult Function( BigInt amount)?  utxosReserved,TResult Function( String recipient)?  recipientNotRegistered,TResult Function( String recipient)?  recipientKeysMismatch,TResult Function( String owner)?  registrationConflict,TResult Function( String mint)?  assetNotSupported,TResult Function( String value)?  invalidPubkey,TResult Function( BigInt maxInputs,  BigInt limit)?  invalidMaxSpendInputs,TResult Function()?  invalidDerivationSignature,TResult Function()?  invalidWalletKeys,TResult Function()?  signatureInvalid,TResult Function( BigInt expected,  BigInt got)?  signatureCountMismatch,TResult Function()?  unknownPendingTransaction,TResult Function( String reason)?  invalidPendingState,TResult Function()?  invalidPendingJournal,TResult Function( BigInt currentHeight,  BigInt lastValidBlockHeight)?  pendingNotExpired,TResult Function()?  proverPolicyMissing,TResult Function()?  proofMalformed,TResult Function()?  proofInvalid,TResult Function()?  transactionTooLarge,TResult Function()?  walletClosed,TResult Function( String reason)?  client,required TResult orElse(),}) {final _that = this;
switch (_that) {
case WalletError_InsufficientPrivateBalance() when insufficientPrivateBalance != null:
return insufficientPrivateBalance(_that.requested,_that.available);case WalletError_MergeRequired() when mergeRequired != null:
return mergeRequired(_that.amount,_that.maxInputs);case WalletError_TooManyInputTrees() when tooManyInputTrees != null:
return tooManyInputTrees(_that.trees,_that.maxTrees);case WalletError_AmountZero() when amountZero != null:
return amountZero();case WalletError_NoPayments() when noPayments != null:
return noPayments();case WalletError_NothingToMerge() when nothingToMerge != null:
return nothingToMerge(_that.mint);case WalletError_MergingDisabled() when mergingDisabled != null:
return mergingDisabled();case WalletError_IndexerBehind() when indexerBehind != null:
return indexerBehind(_that.indexerSlot,_that.rpcSlot);case WalletError_UtxosAlreadySpent() when utxosAlreadySpent != null:
return utxosAlreadySpent();case WalletError_UtxosReserved() when utxosReserved != null:
return utxosReserved(_that.amount);case WalletError_RecipientNotRegistered() when recipientNotRegistered != null:
return recipientNotRegistered(_that.recipient);case WalletError_RecipientKeysMismatch() when recipientKeysMismatch != null:
return recipientKeysMismatch(_that.recipient);case WalletError_RegistrationConflict() when registrationConflict != null:
return registrationConflict(_that.owner);case WalletError_AssetNotSupported() when assetNotSupported != null:
return assetNotSupported(_that.mint);case WalletError_InvalidPubkey() when invalidPubkey != null:
return invalidPubkey(_that.value);case WalletError_InvalidMaxSpendInputs() when invalidMaxSpendInputs != null:
return invalidMaxSpendInputs(_that.maxInputs,_that.limit);case WalletError_InvalidDerivationSignature() when invalidDerivationSignature != null:
return invalidDerivationSignature();case WalletError_InvalidWalletKeys() when invalidWalletKeys != null:
return invalidWalletKeys();case WalletError_SignatureInvalid() when signatureInvalid != null:
return signatureInvalid();case WalletError_SignatureCountMismatch() when signatureCountMismatch != null:
return signatureCountMismatch(_that.expected,_that.got);case WalletError_UnknownPendingTransaction() when unknownPendingTransaction != null:
return unknownPendingTransaction();case WalletError_InvalidPendingState() when invalidPendingState != null:
return invalidPendingState(_that.reason);case WalletError_InvalidPendingJournal() when invalidPendingJournal != null:
return invalidPendingJournal();case WalletError_PendingNotExpired() when pendingNotExpired != null:
return pendingNotExpired(_that.currentHeight,_that.lastValidBlockHeight);case WalletError_ProverPolicyMissing() when proverPolicyMissing != null:
return proverPolicyMissing();case WalletError_ProofMalformed() when proofMalformed != null:
return proofMalformed();case WalletError_ProofInvalid() when proofInvalid != null:
return proofInvalid();case WalletError_TransactionTooLarge() when transactionTooLarge != null:
return transactionTooLarge();case WalletError_WalletClosed() when walletClosed != null:
return walletClosed();case WalletError_Client() when client != null:
return client(_that.reason);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( BigInt requested,  BigInt available)  insufficientPrivateBalance,required TResult Function( BigInt amount,  BigInt maxInputs)  mergeRequired,required TResult Function( BigInt trees,  BigInt maxTrees)  tooManyInputTrees,required TResult Function()  amountZero,required TResult Function()  noPayments,required TResult Function( String? mint)  nothingToMerge,required TResult Function()  mergingDisabled,required TResult Function( BigInt indexerSlot,  BigInt rpcSlot)  indexerBehind,required TResult Function()  utxosAlreadySpent,required TResult Function( BigInt amount)  utxosReserved,required TResult Function( String recipient)  recipientNotRegistered,required TResult Function( String recipient)  recipientKeysMismatch,required TResult Function( String owner)  registrationConflict,required TResult Function( String mint)  assetNotSupported,required TResult Function( String value)  invalidPubkey,required TResult Function( BigInt maxInputs,  BigInt limit)  invalidMaxSpendInputs,required TResult Function()  invalidDerivationSignature,required TResult Function()  invalidWalletKeys,required TResult Function()  signatureInvalid,required TResult Function( BigInt expected,  BigInt got)  signatureCountMismatch,required TResult Function()  unknownPendingTransaction,required TResult Function( String reason)  invalidPendingState,required TResult Function()  invalidPendingJournal,required TResult Function( BigInt currentHeight,  BigInt lastValidBlockHeight)  pendingNotExpired,required TResult Function()  proverPolicyMissing,required TResult Function()  proofMalformed,required TResult Function()  proofInvalid,required TResult Function()  transactionTooLarge,required TResult Function()  walletClosed,required TResult Function( String reason)  client,}) {final _that = this;
switch (_that) {
case WalletError_InsufficientPrivateBalance():
return insufficientPrivateBalance(_that.requested,_that.available);case WalletError_MergeRequired():
return mergeRequired(_that.amount,_that.maxInputs);case WalletError_TooManyInputTrees():
return tooManyInputTrees(_that.trees,_that.maxTrees);case WalletError_AmountZero():
return amountZero();case WalletError_NoPayments():
return noPayments();case WalletError_NothingToMerge():
return nothingToMerge(_that.mint);case WalletError_MergingDisabled():
return mergingDisabled();case WalletError_IndexerBehind():
return indexerBehind(_that.indexerSlot,_that.rpcSlot);case WalletError_UtxosAlreadySpent():
return utxosAlreadySpent();case WalletError_UtxosReserved():
return utxosReserved(_that.amount);case WalletError_RecipientNotRegistered():
return recipientNotRegistered(_that.recipient);case WalletError_RecipientKeysMismatch():
return recipientKeysMismatch(_that.recipient);case WalletError_RegistrationConflict():
return registrationConflict(_that.owner);case WalletError_AssetNotSupported():
return assetNotSupported(_that.mint);case WalletError_InvalidPubkey():
return invalidPubkey(_that.value);case WalletError_InvalidMaxSpendInputs():
return invalidMaxSpendInputs(_that.maxInputs,_that.limit);case WalletError_InvalidDerivationSignature():
return invalidDerivationSignature();case WalletError_InvalidWalletKeys():
return invalidWalletKeys();case WalletError_SignatureInvalid():
return signatureInvalid();case WalletError_SignatureCountMismatch():
return signatureCountMismatch(_that.expected,_that.got);case WalletError_UnknownPendingTransaction():
return unknownPendingTransaction();case WalletError_InvalidPendingState():
return invalidPendingState(_that.reason);case WalletError_InvalidPendingJournal():
return invalidPendingJournal();case WalletError_PendingNotExpired():
return pendingNotExpired(_that.currentHeight,_that.lastValidBlockHeight);case WalletError_ProverPolicyMissing():
return proverPolicyMissing();case WalletError_ProofMalformed():
return proofMalformed();case WalletError_ProofInvalid():
return proofInvalid();case WalletError_TransactionTooLarge():
return transactionTooLarge();case WalletError_WalletClosed():
return walletClosed();case WalletError_Client():
return client(_that.reason);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( BigInt requested,  BigInt available)?  insufficientPrivateBalance,TResult? Function( BigInt amount,  BigInt maxInputs)?  mergeRequired,TResult? Function( BigInt trees,  BigInt maxTrees)?  tooManyInputTrees,TResult? Function()?  amountZero,TResult? Function()?  noPayments,TResult? Function( String? mint)?  nothingToMerge,TResult? Function()?  mergingDisabled,TResult? Function( BigInt indexerSlot,  BigInt rpcSlot)?  indexerBehind,TResult? Function()?  utxosAlreadySpent,TResult? Function( BigInt amount)?  utxosReserved,TResult? Function( String recipient)?  recipientNotRegistered,TResult? Function( String recipient)?  recipientKeysMismatch,TResult? Function( String owner)?  registrationConflict,TResult? Function( String mint)?  assetNotSupported,TResult? Function( String value)?  invalidPubkey,TResult? Function( BigInt maxInputs,  BigInt limit)?  invalidMaxSpendInputs,TResult? Function()?  invalidDerivationSignature,TResult? Function()?  invalidWalletKeys,TResult? Function()?  signatureInvalid,TResult? Function( BigInt expected,  BigInt got)?  signatureCountMismatch,TResult? Function()?  unknownPendingTransaction,TResult? Function( String reason)?  invalidPendingState,TResult? Function()?  invalidPendingJournal,TResult? Function( BigInt currentHeight,  BigInt lastValidBlockHeight)?  pendingNotExpired,TResult? Function()?  proverPolicyMissing,TResult? Function()?  proofMalformed,TResult? Function()?  proofInvalid,TResult? Function()?  transactionTooLarge,TResult? Function()?  walletClosed,TResult? Function( String reason)?  client,}) {final _that = this;
switch (_that) {
case WalletError_InsufficientPrivateBalance() when insufficientPrivateBalance != null:
return insufficientPrivateBalance(_that.requested,_that.available);case WalletError_MergeRequired() when mergeRequired != null:
return mergeRequired(_that.amount,_that.maxInputs);case WalletError_TooManyInputTrees() when tooManyInputTrees != null:
return tooManyInputTrees(_that.trees,_that.maxTrees);case WalletError_AmountZero() when amountZero != null:
return amountZero();case WalletError_NoPayments() when noPayments != null:
return noPayments();case WalletError_NothingToMerge() when nothingToMerge != null:
return nothingToMerge(_that.mint);case WalletError_MergingDisabled() when mergingDisabled != null:
return mergingDisabled();case WalletError_IndexerBehind() when indexerBehind != null:
return indexerBehind(_that.indexerSlot,_that.rpcSlot);case WalletError_UtxosAlreadySpent() when utxosAlreadySpent != null:
return utxosAlreadySpent();case WalletError_UtxosReserved() when utxosReserved != null:
return utxosReserved(_that.amount);case WalletError_RecipientNotRegistered() when recipientNotRegistered != null:
return recipientNotRegistered(_that.recipient);case WalletError_RecipientKeysMismatch() when recipientKeysMismatch != null:
return recipientKeysMismatch(_that.recipient);case WalletError_RegistrationConflict() when registrationConflict != null:
return registrationConflict(_that.owner);case WalletError_AssetNotSupported() when assetNotSupported != null:
return assetNotSupported(_that.mint);case WalletError_InvalidPubkey() when invalidPubkey != null:
return invalidPubkey(_that.value);case WalletError_InvalidMaxSpendInputs() when invalidMaxSpendInputs != null:
return invalidMaxSpendInputs(_that.maxInputs,_that.limit);case WalletError_InvalidDerivationSignature() when invalidDerivationSignature != null:
return invalidDerivationSignature();case WalletError_InvalidWalletKeys() when invalidWalletKeys != null:
return invalidWalletKeys();case WalletError_SignatureInvalid() when signatureInvalid != null:
return signatureInvalid();case WalletError_SignatureCountMismatch() when signatureCountMismatch != null:
return signatureCountMismatch(_that.expected,_that.got);case WalletError_UnknownPendingTransaction() when unknownPendingTransaction != null:
return unknownPendingTransaction();case WalletError_InvalidPendingState() when invalidPendingState != null:
return invalidPendingState(_that.reason);case WalletError_InvalidPendingJournal() when invalidPendingJournal != null:
return invalidPendingJournal();case WalletError_PendingNotExpired() when pendingNotExpired != null:
return pendingNotExpired(_that.currentHeight,_that.lastValidBlockHeight);case WalletError_ProverPolicyMissing() when proverPolicyMissing != null:
return proverPolicyMissing();case WalletError_ProofMalformed() when proofMalformed != null:
return proofMalformed();case WalletError_ProofInvalid() when proofInvalid != null:
return proofInvalid();case WalletError_TransactionTooLarge() when transactionTooLarge != null:
return transactionTooLarge();case WalletError_WalletClosed() when walletClosed != null:
return walletClosed();case WalletError_Client() when client != null:
return client(_that.reason);case _:
  return null;

}
}

}

/// @nodoc


class WalletError_InsufficientPrivateBalance extends WalletError {
  const WalletError_InsufficientPrivateBalance({required this.requested, required this.available}): super._();
  

 final  BigInt requested;
 final  BigInt available;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_InsufficientPrivateBalanceCopyWith<WalletError_InsufficientPrivateBalance> get copyWith => _$WalletError_InsufficientPrivateBalanceCopyWithImpl<WalletError_InsufficientPrivateBalance>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InsufficientPrivateBalance&&(identical(other.requested, requested) || other.requested == requested)&&(identical(other.available, available) || other.available == available));
}


@override
int get hashCode {
    return Object.hash(runtimeType,requested,available);
}

@override
String toString() {
    return 'WalletError.insufficientPrivateBalance(requested: $requested, available: $available)';
}


}

/// @nodoc
abstract mixin class $WalletError_InsufficientPrivateBalanceCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_InsufficientPrivateBalanceCopyWith(WalletError_InsufficientPrivateBalance value, $Res Function(WalletError_InsufficientPrivateBalance) _then) = _$WalletError_InsufficientPrivateBalanceCopyWithImpl;
@useResult
$Res call({
 BigInt requested, BigInt available
});




}
/// @nodoc
class _$WalletError_InsufficientPrivateBalanceCopyWithImpl<$Res>
    implements $WalletError_InsufficientPrivateBalanceCopyWith<$Res> {
  _$WalletError_InsufficientPrivateBalanceCopyWithImpl(this._self, this._then);

  final WalletError_InsufficientPrivateBalance _self;
  final $Res Function(WalletError_InsufficientPrivateBalance) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? requested = null,Object? available = null,}) {
  return _then(WalletError_InsufficientPrivateBalance(
requested: null == requested ? _self.requested : requested // ignore: cast_nullable_to_non_nullable
as BigInt,available: null == available ? _self.available : available // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_MergeRequired extends WalletError {
  const WalletError_MergeRequired({required this.amount, required this.maxInputs}): super._();
  

 final  BigInt amount;
 final  BigInt maxInputs;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_MergeRequiredCopyWith<WalletError_MergeRequired> get copyWith => _$WalletError_MergeRequiredCopyWithImpl<WalletError_MergeRequired>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_MergeRequired&&(identical(other.amount, amount) || other.amount == amount)&&(identical(other.maxInputs, maxInputs) || other.maxInputs == maxInputs));
}


@override
int get hashCode {
    return Object.hash(runtimeType,amount,maxInputs);
}

@override
String toString() {
    return 'WalletError.mergeRequired(amount: $amount, maxInputs: $maxInputs)';
}


}

/// @nodoc
abstract mixin class $WalletError_MergeRequiredCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_MergeRequiredCopyWith(WalletError_MergeRequired value, $Res Function(WalletError_MergeRequired) _then) = _$WalletError_MergeRequiredCopyWithImpl;
@useResult
$Res call({
 BigInt amount, BigInt maxInputs
});




}
/// @nodoc
class _$WalletError_MergeRequiredCopyWithImpl<$Res>
    implements $WalletError_MergeRequiredCopyWith<$Res> {
  _$WalletError_MergeRequiredCopyWithImpl(this._self, this._then);

  final WalletError_MergeRequired _self;
  final $Res Function(WalletError_MergeRequired) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? amount = null,Object? maxInputs = null,}) {
  return _then(WalletError_MergeRequired(
amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,maxInputs: null == maxInputs ? _self.maxInputs : maxInputs // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_TooManyInputTrees extends WalletError {
  const WalletError_TooManyInputTrees({required this.trees, required this.maxTrees}): super._();
  

 final  BigInt trees;
 final  BigInt maxTrees;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_TooManyInputTreesCopyWith<WalletError_TooManyInputTrees> get copyWith => _$WalletError_TooManyInputTreesCopyWithImpl<WalletError_TooManyInputTrees>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_TooManyInputTrees&&(identical(other.trees, trees) || other.trees == trees)&&(identical(other.maxTrees, maxTrees) || other.maxTrees == maxTrees));
}


@override
int get hashCode {
    return Object.hash(runtimeType,trees,maxTrees);
}

@override
String toString() {
    return 'WalletError.tooManyInputTrees(trees: $trees, maxTrees: $maxTrees)';
}


}

/// @nodoc
abstract mixin class $WalletError_TooManyInputTreesCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_TooManyInputTreesCopyWith(WalletError_TooManyInputTrees value, $Res Function(WalletError_TooManyInputTrees) _then) = _$WalletError_TooManyInputTreesCopyWithImpl;
@useResult
$Res call({
 BigInt trees, BigInt maxTrees
});




}
/// @nodoc
class _$WalletError_TooManyInputTreesCopyWithImpl<$Res>
    implements $WalletError_TooManyInputTreesCopyWith<$Res> {
  _$WalletError_TooManyInputTreesCopyWithImpl(this._self, this._then);

  final WalletError_TooManyInputTrees _self;
  final $Res Function(WalletError_TooManyInputTrees) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? trees = null,Object? maxTrees = null,}) {
  return _then(WalletError_TooManyInputTrees(
trees: null == trees ? _self.trees : trees // ignore: cast_nullable_to_non_nullable
as BigInt,maxTrees: null == maxTrees ? _self.maxTrees : maxTrees // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_AmountZero extends WalletError {
  const WalletError_AmountZero(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_AmountZero);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.amountZero()';
}


}




/// @nodoc


class WalletError_NoPayments extends WalletError {
  const WalletError_NoPayments(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_NoPayments);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.noPayments()';
}


}




/// @nodoc


class WalletError_NothingToMerge extends WalletError {
  const WalletError_NothingToMerge({this.mint}): super._();
  

 final  String? mint;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_NothingToMergeCopyWith<WalletError_NothingToMerge> get copyWith => _$WalletError_NothingToMergeCopyWithImpl<WalletError_NothingToMerge>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_NothingToMerge&&(identical(other.mint, mint) || other.mint == mint));
}


@override
int get hashCode {
    return Object.hash(runtimeType,mint);
}

@override
String toString() {
    return 'WalletError.nothingToMerge(mint: $mint)';
}


}

/// @nodoc
abstract mixin class $WalletError_NothingToMergeCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_NothingToMergeCopyWith(WalletError_NothingToMerge value, $Res Function(WalletError_NothingToMerge) _then) = _$WalletError_NothingToMergeCopyWithImpl;
@useResult
$Res call({
 String? mint
});




}
/// @nodoc
class _$WalletError_NothingToMergeCopyWithImpl<$Res>
    implements $WalletError_NothingToMergeCopyWith<$Res> {
  _$WalletError_NothingToMergeCopyWithImpl(this._self, this._then);

  final WalletError_NothingToMerge _self;
  final $Res Function(WalletError_NothingToMerge) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? mint = freezed,}) {
  return _then(WalletError_NothingToMerge(
mint: freezed == mint ? _self.mint : mint // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

/// @nodoc


class WalletError_MergingDisabled extends WalletError {
  const WalletError_MergingDisabled(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_MergingDisabled);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.mergingDisabled()';
}


}




/// @nodoc


class WalletError_IndexerBehind extends WalletError {
  const WalletError_IndexerBehind({required this.indexerSlot, required this.rpcSlot}): super._();
  

 final  BigInt indexerSlot;
 final  BigInt rpcSlot;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_IndexerBehindCopyWith<WalletError_IndexerBehind> get copyWith => _$WalletError_IndexerBehindCopyWithImpl<WalletError_IndexerBehind>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_IndexerBehind&&(identical(other.indexerSlot, indexerSlot) || other.indexerSlot == indexerSlot)&&(identical(other.rpcSlot, rpcSlot) || other.rpcSlot == rpcSlot));
}


@override
int get hashCode {
    return Object.hash(runtimeType,indexerSlot,rpcSlot);
}

@override
String toString() {
    return 'WalletError.indexerBehind(indexerSlot: $indexerSlot, rpcSlot: $rpcSlot)';
}


}

/// @nodoc
abstract mixin class $WalletError_IndexerBehindCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_IndexerBehindCopyWith(WalletError_IndexerBehind value, $Res Function(WalletError_IndexerBehind) _then) = _$WalletError_IndexerBehindCopyWithImpl;
@useResult
$Res call({
 BigInt indexerSlot, BigInt rpcSlot
});




}
/// @nodoc
class _$WalletError_IndexerBehindCopyWithImpl<$Res>
    implements $WalletError_IndexerBehindCopyWith<$Res> {
  _$WalletError_IndexerBehindCopyWithImpl(this._self, this._then);

  final WalletError_IndexerBehind _self;
  final $Res Function(WalletError_IndexerBehind) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? indexerSlot = null,Object? rpcSlot = null,}) {
  return _then(WalletError_IndexerBehind(
indexerSlot: null == indexerSlot ? _self.indexerSlot : indexerSlot // ignore: cast_nullable_to_non_nullable
as BigInt,rpcSlot: null == rpcSlot ? _self.rpcSlot : rpcSlot // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_UtxosAlreadySpent extends WalletError {
  const WalletError_UtxosAlreadySpent(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_UtxosAlreadySpent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.utxosAlreadySpent()';
}


}




/// @nodoc


class WalletError_UtxosReserved extends WalletError {
  const WalletError_UtxosReserved({required this.amount}): super._();
  

 final  BigInt amount;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_UtxosReservedCopyWith<WalletError_UtxosReserved> get copyWith => _$WalletError_UtxosReservedCopyWithImpl<WalletError_UtxosReserved>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_UtxosReserved&&(identical(other.amount, amount) || other.amount == amount));
}


@override
int get hashCode {
    return Object.hash(runtimeType,amount);
}

@override
String toString() {
    return 'WalletError.utxosReserved(amount: $amount)';
}


}

/// @nodoc
abstract mixin class $WalletError_UtxosReservedCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_UtxosReservedCopyWith(WalletError_UtxosReserved value, $Res Function(WalletError_UtxosReserved) _then) = _$WalletError_UtxosReservedCopyWithImpl;
@useResult
$Res call({
 BigInt amount
});




}
/// @nodoc
class _$WalletError_UtxosReservedCopyWithImpl<$Res>
    implements $WalletError_UtxosReservedCopyWith<$Res> {
  _$WalletError_UtxosReservedCopyWithImpl(this._self, this._then);

  final WalletError_UtxosReserved _self;
  final $Res Function(WalletError_UtxosReserved) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? amount = null,}) {
  return _then(WalletError_UtxosReserved(
amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_RecipientNotRegistered extends WalletError {
  const WalletError_RecipientNotRegistered({required this.recipient}): super._();
  

 final  String recipient;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_RecipientNotRegisteredCopyWith<WalletError_RecipientNotRegistered> get copyWith => _$WalletError_RecipientNotRegisteredCopyWithImpl<WalletError_RecipientNotRegistered>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_RecipientNotRegistered&&(identical(other.recipient, recipient) || other.recipient == recipient));
}


@override
int get hashCode {
    return Object.hash(runtimeType,recipient);
}

@override
String toString() {
    return 'WalletError.recipientNotRegistered(recipient: $recipient)';
}


}

/// @nodoc
abstract mixin class $WalletError_RecipientNotRegisteredCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_RecipientNotRegisteredCopyWith(WalletError_RecipientNotRegistered value, $Res Function(WalletError_RecipientNotRegistered) _then) = _$WalletError_RecipientNotRegisteredCopyWithImpl;
@useResult
$Res call({
 String recipient
});




}
/// @nodoc
class _$WalletError_RecipientNotRegisteredCopyWithImpl<$Res>
    implements $WalletError_RecipientNotRegisteredCopyWith<$Res> {
  _$WalletError_RecipientNotRegisteredCopyWithImpl(this._self, this._then);

  final WalletError_RecipientNotRegistered _self;
  final $Res Function(WalletError_RecipientNotRegistered) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? recipient = null,}) {
  return _then(WalletError_RecipientNotRegistered(
recipient: null == recipient ? _self.recipient : recipient // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class WalletError_RecipientKeysMismatch extends WalletError {
  const WalletError_RecipientKeysMismatch({required this.recipient}): super._();
  

 final  String recipient;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_RecipientKeysMismatchCopyWith<WalletError_RecipientKeysMismatch> get copyWith => _$WalletError_RecipientKeysMismatchCopyWithImpl<WalletError_RecipientKeysMismatch>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_RecipientKeysMismatch&&(identical(other.recipient, recipient) || other.recipient == recipient));
}


@override
int get hashCode {
    return Object.hash(runtimeType,recipient);
}

@override
String toString() {
    return 'WalletError.recipientKeysMismatch(recipient: $recipient)';
}


}

/// @nodoc
abstract mixin class $WalletError_RecipientKeysMismatchCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_RecipientKeysMismatchCopyWith(WalletError_RecipientKeysMismatch value, $Res Function(WalletError_RecipientKeysMismatch) _then) = _$WalletError_RecipientKeysMismatchCopyWithImpl;
@useResult
$Res call({
 String recipient
});




}
/// @nodoc
class _$WalletError_RecipientKeysMismatchCopyWithImpl<$Res>
    implements $WalletError_RecipientKeysMismatchCopyWith<$Res> {
  _$WalletError_RecipientKeysMismatchCopyWithImpl(this._self, this._then);

  final WalletError_RecipientKeysMismatch _self;
  final $Res Function(WalletError_RecipientKeysMismatch) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? recipient = null,}) {
  return _then(WalletError_RecipientKeysMismatch(
recipient: null == recipient ? _self.recipient : recipient // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class WalletError_RegistrationConflict extends WalletError {
  const WalletError_RegistrationConflict({required this.owner}): super._();
  

 final  String owner;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_RegistrationConflictCopyWith<WalletError_RegistrationConflict> get copyWith => _$WalletError_RegistrationConflictCopyWithImpl<WalletError_RegistrationConflict>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_RegistrationConflict&&(identical(other.owner, owner) || other.owner == owner));
}


@override
int get hashCode {
    return Object.hash(runtimeType,owner);
}

@override
String toString() {
    return 'WalletError.registrationConflict(owner: $owner)';
}


}

/// @nodoc
abstract mixin class $WalletError_RegistrationConflictCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_RegistrationConflictCopyWith(WalletError_RegistrationConflict value, $Res Function(WalletError_RegistrationConflict) _then) = _$WalletError_RegistrationConflictCopyWithImpl;
@useResult
$Res call({
 String owner
});




}
/// @nodoc
class _$WalletError_RegistrationConflictCopyWithImpl<$Res>
    implements $WalletError_RegistrationConflictCopyWith<$Res> {
  _$WalletError_RegistrationConflictCopyWithImpl(this._self, this._then);

  final WalletError_RegistrationConflict _self;
  final $Res Function(WalletError_RegistrationConflict) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? owner = null,}) {
  return _then(WalletError_RegistrationConflict(
owner: null == owner ? _self.owner : owner // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class WalletError_AssetNotSupported extends WalletError {
  const WalletError_AssetNotSupported({required this.mint}): super._();
  

 final  String mint;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_AssetNotSupportedCopyWith<WalletError_AssetNotSupported> get copyWith => _$WalletError_AssetNotSupportedCopyWithImpl<WalletError_AssetNotSupported>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_AssetNotSupported&&(identical(other.mint, mint) || other.mint == mint));
}


@override
int get hashCode {
    return Object.hash(runtimeType,mint);
}

@override
String toString() {
    return 'WalletError.assetNotSupported(mint: $mint)';
}


}

/// @nodoc
abstract mixin class $WalletError_AssetNotSupportedCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_AssetNotSupportedCopyWith(WalletError_AssetNotSupported value, $Res Function(WalletError_AssetNotSupported) _then) = _$WalletError_AssetNotSupportedCopyWithImpl;
@useResult
$Res call({
 String mint
});




}
/// @nodoc
class _$WalletError_AssetNotSupportedCopyWithImpl<$Res>
    implements $WalletError_AssetNotSupportedCopyWith<$Res> {
  _$WalletError_AssetNotSupportedCopyWithImpl(this._self, this._then);

  final WalletError_AssetNotSupported _self;
  final $Res Function(WalletError_AssetNotSupported) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? mint = null,}) {
  return _then(WalletError_AssetNotSupported(
mint: null == mint ? _self.mint : mint // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class WalletError_InvalidPubkey extends WalletError {
  const WalletError_InvalidPubkey({required this.value}): super._();
  

 final  String value;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_InvalidPubkeyCopyWith<WalletError_InvalidPubkey> get copyWith => _$WalletError_InvalidPubkeyCopyWithImpl<WalletError_InvalidPubkey>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InvalidPubkey&&(identical(other.value, value) || other.value == value));
}


@override
int get hashCode {
    return Object.hash(runtimeType,value);
}

@override
String toString() {
    return 'WalletError.invalidPubkey(value: $value)';
}


}

/// @nodoc
abstract mixin class $WalletError_InvalidPubkeyCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_InvalidPubkeyCopyWith(WalletError_InvalidPubkey value, $Res Function(WalletError_InvalidPubkey) _then) = _$WalletError_InvalidPubkeyCopyWithImpl;
@useResult
$Res call({
 String value
});




}
/// @nodoc
class _$WalletError_InvalidPubkeyCopyWithImpl<$Res>
    implements $WalletError_InvalidPubkeyCopyWith<$Res> {
  _$WalletError_InvalidPubkeyCopyWithImpl(this._self, this._then);

  final WalletError_InvalidPubkey _self;
  final $Res Function(WalletError_InvalidPubkey) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? value = null,}) {
  return _then(WalletError_InvalidPubkey(
value: null == value ? _self.value : value // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class WalletError_InvalidMaxSpendInputs extends WalletError {
  const WalletError_InvalidMaxSpendInputs({required this.maxInputs, required this.limit}): super._();
  

 final  BigInt maxInputs;
 final  BigInt limit;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_InvalidMaxSpendInputsCopyWith<WalletError_InvalidMaxSpendInputs> get copyWith => _$WalletError_InvalidMaxSpendInputsCopyWithImpl<WalletError_InvalidMaxSpendInputs>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InvalidMaxSpendInputs&&(identical(other.maxInputs, maxInputs) || other.maxInputs == maxInputs)&&(identical(other.limit, limit) || other.limit == limit));
}


@override
int get hashCode {
    return Object.hash(runtimeType,maxInputs,limit);
}

@override
String toString() {
    return 'WalletError.invalidMaxSpendInputs(maxInputs: $maxInputs, limit: $limit)';
}


}

/// @nodoc
abstract mixin class $WalletError_InvalidMaxSpendInputsCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_InvalidMaxSpendInputsCopyWith(WalletError_InvalidMaxSpendInputs value, $Res Function(WalletError_InvalidMaxSpendInputs) _then) = _$WalletError_InvalidMaxSpendInputsCopyWithImpl;
@useResult
$Res call({
 BigInt maxInputs, BigInt limit
});




}
/// @nodoc
class _$WalletError_InvalidMaxSpendInputsCopyWithImpl<$Res>
    implements $WalletError_InvalidMaxSpendInputsCopyWith<$Res> {
  _$WalletError_InvalidMaxSpendInputsCopyWithImpl(this._self, this._then);

  final WalletError_InvalidMaxSpendInputs _self;
  final $Res Function(WalletError_InvalidMaxSpendInputs) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? maxInputs = null,Object? limit = null,}) {
  return _then(WalletError_InvalidMaxSpendInputs(
maxInputs: null == maxInputs ? _self.maxInputs : maxInputs // ignore: cast_nullable_to_non_nullable
as BigInt,limit: null == limit ? _self.limit : limit // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_InvalidDerivationSignature extends WalletError {
  const WalletError_InvalidDerivationSignature(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InvalidDerivationSignature);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.invalidDerivationSignature()';
}


}




/// @nodoc


class WalletError_InvalidWalletKeys extends WalletError {
  const WalletError_InvalidWalletKeys(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InvalidWalletKeys);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.invalidWalletKeys()';
}


}




/// @nodoc


class WalletError_SignatureInvalid extends WalletError {
  const WalletError_SignatureInvalid(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_SignatureInvalid);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.signatureInvalid()';
}


}




/// @nodoc


class WalletError_SignatureCountMismatch extends WalletError {
  const WalletError_SignatureCountMismatch({required this.expected, required this.got}): super._();
  

 final  BigInt expected;
 final  BigInt got;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_SignatureCountMismatchCopyWith<WalletError_SignatureCountMismatch> get copyWith => _$WalletError_SignatureCountMismatchCopyWithImpl<WalletError_SignatureCountMismatch>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_SignatureCountMismatch&&(identical(other.expected, expected) || other.expected == expected)&&(identical(other.got, got) || other.got == got));
}


@override
int get hashCode {
    return Object.hash(runtimeType,expected,got);
}

@override
String toString() {
    return 'WalletError.signatureCountMismatch(expected: $expected, got: $got)';
}


}

/// @nodoc
abstract mixin class $WalletError_SignatureCountMismatchCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_SignatureCountMismatchCopyWith(WalletError_SignatureCountMismatch value, $Res Function(WalletError_SignatureCountMismatch) _then) = _$WalletError_SignatureCountMismatchCopyWithImpl;
@useResult
$Res call({
 BigInt expected, BigInt got
});




}
/// @nodoc
class _$WalletError_SignatureCountMismatchCopyWithImpl<$Res>
    implements $WalletError_SignatureCountMismatchCopyWith<$Res> {
  _$WalletError_SignatureCountMismatchCopyWithImpl(this._self, this._then);

  final WalletError_SignatureCountMismatch _self;
  final $Res Function(WalletError_SignatureCountMismatch) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? expected = null,Object? got = null,}) {
  return _then(WalletError_SignatureCountMismatch(
expected: null == expected ? _self.expected : expected // ignore: cast_nullable_to_non_nullable
as BigInt,got: null == got ? _self.got : got // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_UnknownPendingTransaction extends WalletError {
  const WalletError_UnknownPendingTransaction(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_UnknownPendingTransaction);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.unknownPendingTransaction()';
}


}




/// @nodoc


class WalletError_InvalidPendingState extends WalletError {
  const WalletError_InvalidPendingState({required this.reason}): super._();
  

 final  String reason;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_InvalidPendingStateCopyWith<WalletError_InvalidPendingState> get copyWith => _$WalletError_InvalidPendingStateCopyWithImpl<WalletError_InvalidPendingState>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InvalidPendingState&&(identical(other.reason, reason) || other.reason == reason));
}


@override
int get hashCode {
    return Object.hash(runtimeType,reason);
}

@override
String toString() {
    return 'WalletError.invalidPendingState(reason: $reason)';
}


}

/// @nodoc
abstract mixin class $WalletError_InvalidPendingStateCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_InvalidPendingStateCopyWith(WalletError_InvalidPendingState value, $Res Function(WalletError_InvalidPendingState) _then) = _$WalletError_InvalidPendingStateCopyWithImpl;
@useResult
$Res call({
 String reason
});




}
/// @nodoc
class _$WalletError_InvalidPendingStateCopyWithImpl<$Res>
    implements $WalletError_InvalidPendingStateCopyWith<$Res> {
  _$WalletError_InvalidPendingStateCopyWithImpl(this._self, this._then);

  final WalletError_InvalidPendingState _self;
  final $Res Function(WalletError_InvalidPendingState) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? reason = null,}) {
  return _then(WalletError_InvalidPendingState(
reason: null == reason ? _self.reason : reason // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class WalletError_InvalidPendingJournal extends WalletError {
  const WalletError_InvalidPendingJournal(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_InvalidPendingJournal);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.invalidPendingJournal()';
}


}




/// @nodoc


class WalletError_PendingNotExpired extends WalletError {
  const WalletError_PendingNotExpired({required this.currentHeight, required this.lastValidBlockHeight}): super._();
  

 final  BigInt currentHeight;
 final  BigInt lastValidBlockHeight;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_PendingNotExpiredCopyWith<WalletError_PendingNotExpired> get copyWith => _$WalletError_PendingNotExpiredCopyWithImpl<WalletError_PendingNotExpired>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_PendingNotExpired&&(identical(other.currentHeight, currentHeight) || other.currentHeight == currentHeight)&&(identical(other.lastValidBlockHeight, lastValidBlockHeight) || other.lastValidBlockHeight == lastValidBlockHeight));
}


@override
int get hashCode {
    return Object.hash(runtimeType,currentHeight,lastValidBlockHeight);
}

@override
String toString() {
    return 'WalletError.pendingNotExpired(currentHeight: $currentHeight, lastValidBlockHeight: $lastValidBlockHeight)';
}


}

/// @nodoc
abstract mixin class $WalletError_PendingNotExpiredCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_PendingNotExpiredCopyWith(WalletError_PendingNotExpired value, $Res Function(WalletError_PendingNotExpired) _then) = _$WalletError_PendingNotExpiredCopyWithImpl;
@useResult
$Res call({
 BigInt currentHeight, BigInt lastValidBlockHeight
});




}
/// @nodoc
class _$WalletError_PendingNotExpiredCopyWithImpl<$Res>
    implements $WalletError_PendingNotExpiredCopyWith<$Res> {
  _$WalletError_PendingNotExpiredCopyWithImpl(this._self, this._then);

  final WalletError_PendingNotExpired _self;
  final $Res Function(WalletError_PendingNotExpired) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? currentHeight = null,Object? lastValidBlockHeight = null,}) {
  return _then(WalletError_PendingNotExpired(
currentHeight: null == currentHeight ? _self.currentHeight : currentHeight // ignore: cast_nullable_to_non_nullable
as BigInt,lastValidBlockHeight: null == lastValidBlockHeight ? _self.lastValidBlockHeight : lastValidBlockHeight // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class WalletError_ProverPolicyMissing extends WalletError {
  const WalletError_ProverPolicyMissing(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_ProverPolicyMissing);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.proverPolicyMissing()';
}


}




/// @nodoc


class WalletError_ProofMalformed extends WalletError {
  const WalletError_ProofMalformed(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_ProofMalformed);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.proofMalformed()';
}


}




/// @nodoc


class WalletError_ProofInvalid extends WalletError {
  const WalletError_ProofInvalid(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_ProofInvalid);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.proofInvalid()';
}


}




/// @nodoc


class WalletError_TransactionTooLarge extends WalletError {
  const WalletError_TransactionTooLarge(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_TransactionTooLarge);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.transactionTooLarge()';
}


}




/// @nodoc


class WalletError_WalletClosed extends WalletError {
  const WalletError_WalletClosed(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_WalletClosed);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'WalletError.walletClosed()';
}


}




/// @nodoc


class WalletError_Client extends WalletError {
  const WalletError_Client({required this.reason}): super._();
  

 final  String reason;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$WalletError_ClientCopyWith<WalletError_Client> get copyWith => _$WalletError_ClientCopyWithImpl<WalletError_Client>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is WalletError_Client&&(identical(other.reason, reason) || other.reason == reason));
}


@override
int get hashCode {
    return Object.hash(runtimeType,reason);
}

@override
String toString() {
    return 'WalletError.client(reason: $reason)';
}


}

/// @nodoc
abstract mixin class $WalletError_ClientCopyWith<$Res> implements $WalletErrorCopyWith<$Res> {
  factory $WalletError_ClientCopyWith(WalletError_Client value, $Res Function(WalletError_Client) _then) = _$WalletError_ClientCopyWithImpl;
@useResult
$Res call({
 String reason
});




}
/// @nodoc
class _$WalletError_ClientCopyWithImpl<$Res>
    implements $WalletError_ClientCopyWith<$Res> {
  _$WalletError_ClientCopyWithImpl(this._self, this._then);

  final WalletError_Client _self;
  final $Res Function(WalletError_Client) _then;

/// Create a copy of WalletError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? reason = null,}) {
  return _then(WalletError_Client(
reason: null == reason ? _self.reason : reason // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
