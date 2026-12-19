// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'types.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$Operation {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Operation);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'Operation()';
}


}

/// @nodoc
class $OperationCopyWith<$Res>  {
$OperationCopyWith(Operation _, $Res Function(Operation) __);
}


/// Adds pattern-matching-related methods to [Operation].
extension OperationPatterns on Operation {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( Operation_Registration value)?  registration,TResult Function( Operation_Merging value)?  merging,TResult Function( Operation_Deposit value)?  deposit,TResult Function( Operation_Spend value)?  spend,TResult Function( Operation_Merge value)?  merge,required TResult orElse(),}){
final _that = this;
switch (_that) {
case Operation_Registration() when registration != null:
return registration(_that);case Operation_Merging() when merging != null:
return merging(_that);case Operation_Deposit() when deposit != null:
return deposit(_that);case Operation_Spend() when spend != null:
return spend(_that);case Operation_Merge() when merge != null:
return merge(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( Operation_Registration value)  registration,required TResult Function( Operation_Merging value)  merging,required TResult Function( Operation_Deposit value)  deposit,required TResult Function( Operation_Spend value)  spend,required TResult Function( Operation_Merge value)  merge,}){
final _that = this;
switch (_that) {
case Operation_Registration():
return registration(_that);case Operation_Merging():
return merging(_that);case Operation_Deposit():
return deposit(_that);case Operation_Spend():
return spend(_that);case Operation_Merge():
return merge(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( Operation_Registration value)?  registration,TResult? Function( Operation_Merging value)?  merging,TResult? Function( Operation_Deposit value)?  deposit,TResult? Function( Operation_Spend value)?  spend,TResult? Function( Operation_Merge value)?  merge,}){
final _that = this;
switch (_that) {
case Operation_Registration() when registration != null:
return registration(_that);case Operation_Merging() when merging != null:
return merging(_that);case Operation_Deposit() when deposit != null:
return deposit(_that);case Operation_Spend() when spend != null:
return spend(_that);case Operation_Merge() when merge != null:
return merge(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( bool enableMerging)?  registration,TResult Function( bool enabled)?  merging,TResult Function( String? mint,  BigInt amount,  bool createsSplInterface)?  deposit,TResult Function( String? mint,  List<Payment> payments,  List<String> createdTokenAccounts)?  spend,TResult Function( String? mint,  BigInt amount)?  merge,required TResult orElse(),}) {final _that = this;
switch (_that) {
case Operation_Registration() when registration != null:
return registration(_that.enableMerging);case Operation_Merging() when merging != null:
return merging(_that.enabled);case Operation_Deposit() when deposit != null:
return deposit(_that.mint,_that.amount,_that.createsSplInterface);case Operation_Spend() when spend != null:
return spend(_that.mint,_that.payments,_that.createdTokenAccounts);case Operation_Merge() when merge != null:
return merge(_that.mint,_that.amount);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( bool enableMerging)  registration,required TResult Function( bool enabled)  merging,required TResult Function( String? mint,  BigInt amount,  bool createsSplInterface)  deposit,required TResult Function( String? mint,  List<Payment> payments,  List<String> createdTokenAccounts)  spend,required TResult Function( String? mint,  BigInt amount)  merge,}) {final _that = this;
switch (_that) {
case Operation_Registration():
return registration(_that.enableMerging);case Operation_Merging():
return merging(_that.enabled);case Operation_Deposit():
return deposit(_that.mint,_that.amount,_that.createsSplInterface);case Operation_Spend():
return spend(_that.mint,_that.payments,_that.createdTokenAccounts);case Operation_Merge():
return merge(_that.mint,_that.amount);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( bool enableMerging)?  registration,TResult? Function( bool enabled)?  merging,TResult? Function( String? mint,  BigInt amount,  bool createsSplInterface)?  deposit,TResult? Function( String? mint,  List<Payment> payments,  List<String> createdTokenAccounts)?  spend,TResult? Function( String? mint,  BigInt amount)?  merge,}) {final _that = this;
switch (_that) {
case Operation_Registration() when registration != null:
return registration(_that.enableMerging);case Operation_Merging() when merging != null:
return merging(_that.enabled);case Operation_Deposit() when deposit != null:
return deposit(_that.mint,_that.amount,_that.createsSplInterface);case Operation_Spend() when spend != null:
return spend(_that.mint,_that.payments,_that.createdTokenAccounts);case Operation_Merge() when merge != null:
return merge(_that.mint,_that.amount);case _:
  return null;

}
}

}

/// @nodoc


class Operation_Registration extends Operation {
  const Operation_Registration({required this.enableMerging}): super._();
  

 final  bool enableMerging;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Operation_RegistrationCopyWith<Operation_Registration> get copyWith => _$Operation_RegistrationCopyWithImpl<Operation_Registration>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Operation_Registration&&(identical(other.enableMerging, enableMerging) || other.enableMerging == enableMerging));
}


@override
int get hashCode {
    return Object.hash(runtimeType,enableMerging);
}

@override
String toString() {
    return 'Operation.registration(enableMerging: $enableMerging)';
}


}

/// @nodoc
abstract mixin class $Operation_RegistrationCopyWith<$Res> implements $OperationCopyWith<$Res> {
  factory $Operation_RegistrationCopyWith(Operation_Registration value, $Res Function(Operation_Registration) _then) = _$Operation_RegistrationCopyWithImpl;
@useResult
$Res call({
 bool enableMerging
});




}
/// @nodoc
class _$Operation_RegistrationCopyWithImpl<$Res>
    implements $Operation_RegistrationCopyWith<$Res> {
  _$Operation_RegistrationCopyWithImpl(this._self, this._then);

  final Operation_Registration _self;
  final $Res Function(Operation_Registration) _then;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? enableMerging = null,}) {
  return _then(Operation_Registration(
enableMerging: null == enableMerging ? _self.enableMerging : enableMerging // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class Operation_Merging extends Operation {
  const Operation_Merging({required this.enabled}): super._();
  

 final  bool enabled;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Operation_MergingCopyWith<Operation_Merging> get copyWith => _$Operation_MergingCopyWithImpl<Operation_Merging>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Operation_Merging&&(identical(other.enabled, enabled) || other.enabled == enabled));
}


@override
int get hashCode {
    return Object.hash(runtimeType,enabled);
}

@override
String toString() {
    return 'Operation.merging(enabled: $enabled)';
}


}

/// @nodoc
abstract mixin class $Operation_MergingCopyWith<$Res> implements $OperationCopyWith<$Res> {
  factory $Operation_MergingCopyWith(Operation_Merging value, $Res Function(Operation_Merging) _then) = _$Operation_MergingCopyWithImpl;
@useResult
$Res call({
 bool enabled
});




}
/// @nodoc
class _$Operation_MergingCopyWithImpl<$Res>
    implements $Operation_MergingCopyWith<$Res> {
  _$Operation_MergingCopyWithImpl(this._self, this._then);

  final Operation_Merging _self;
  final $Res Function(Operation_Merging) _then;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? enabled = null,}) {
  return _then(Operation_Merging(
enabled: null == enabled ? _self.enabled : enabled // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class Operation_Deposit extends Operation {
  const Operation_Deposit({this.mint, required this.amount, required this.createsSplInterface}): super._();
  

 final  String? mint;
 final  BigInt amount;
 final  bool createsSplInterface;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Operation_DepositCopyWith<Operation_Deposit> get copyWith => _$Operation_DepositCopyWithImpl<Operation_Deposit>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Operation_Deposit&&(identical(other.mint, mint) || other.mint == mint)&&(identical(other.amount, amount) || other.amount == amount)&&(identical(other.createsSplInterface, createsSplInterface) || other.createsSplInterface == createsSplInterface));
}


@override
int get hashCode {
    return Object.hash(runtimeType,mint,amount,createsSplInterface);
}

@override
String toString() {
    return 'Operation.deposit(mint: $mint, amount: $amount, createsSplInterface: $createsSplInterface)';
}


}

/// @nodoc
abstract mixin class $Operation_DepositCopyWith<$Res> implements $OperationCopyWith<$Res> {
  factory $Operation_DepositCopyWith(Operation_Deposit value, $Res Function(Operation_Deposit) _then) = _$Operation_DepositCopyWithImpl;
@useResult
$Res call({
 String? mint, BigInt amount, bool createsSplInterface
});




}
/// @nodoc
class _$Operation_DepositCopyWithImpl<$Res>
    implements $Operation_DepositCopyWith<$Res> {
  _$Operation_DepositCopyWithImpl(this._self, this._then);

  final Operation_Deposit _self;
  final $Res Function(Operation_Deposit) _then;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? mint = freezed,Object? amount = null,Object? createsSplInterface = null,}) {
  return _then(Operation_Deposit(
mint: freezed == mint ? _self.mint : mint // ignore: cast_nullable_to_non_nullable
as String?,amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,createsSplInterface: null == createsSplInterface ? _self.createsSplInterface : createsSplInterface // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class Operation_Spend extends Operation {
  const Operation_Spend({this.mint, required  List<Payment> payments, required  List<String> createdTokenAccounts}): _payments = payments,_createdTokenAccounts = createdTokenAccounts,super._();
  

 final  String? mint;
 final  List<Payment> _payments;
 List<Payment> get payments {
  if (_payments is EqualUnmodifiableListView) return _payments;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_payments);
}

 final  List<String> _createdTokenAccounts;
 List<String> get createdTokenAccounts {
  if (_createdTokenAccounts is EqualUnmodifiableListView) return _createdTokenAccounts;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_createdTokenAccounts);
}


/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Operation_SpendCopyWith<Operation_Spend> get copyWith => _$Operation_SpendCopyWithImpl<Operation_Spend>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Operation_Spend&&(identical(other.mint, mint) || other.mint == mint)&&const DeepCollectionEquality().equals(other.payments, _payments)&&const DeepCollectionEquality().equals(other.createdTokenAccounts, _createdTokenAccounts));
}


@override
int get hashCode {
    return Object.hash(runtimeType,mint,const DeepCollectionEquality().hash(_payments),const DeepCollectionEquality().hash(_createdTokenAccounts));
}

@override
String toString() {
    return 'Operation.spend(mint: $mint, payments: $payments, createdTokenAccounts: $createdTokenAccounts)';
}


}

/// @nodoc
abstract mixin class $Operation_SpendCopyWith<$Res> implements $OperationCopyWith<$Res> {
  factory $Operation_SpendCopyWith(Operation_Spend value, $Res Function(Operation_Spend) _then) = _$Operation_SpendCopyWithImpl;
@useResult
$Res call({
 String? mint, List<Payment> payments, List<String> createdTokenAccounts
});




}
/// @nodoc
class _$Operation_SpendCopyWithImpl<$Res>
    implements $Operation_SpendCopyWith<$Res> {
  _$Operation_SpendCopyWithImpl(this._self, this._then);

  final Operation_Spend _self;
  final $Res Function(Operation_Spend) _then;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? mint = freezed,Object? payments = null,Object? createdTokenAccounts = null,}) {
  return _then(Operation_Spend(
mint: freezed == mint ? _self.mint : mint // ignore: cast_nullable_to_non_nullable
as String?,payments: null == payments ? _self._payments : payments // ignore: cast_nullable_to_non_nullable
as List<Payment>,createdTokenAccounts: null == createdTokenAccounts ? _self._createdTokenAccounts : createdTokenAccounts // ignore: cast_nullable_to_non_nullable
as List<String>,
  ));
}


}

/// @nodoc


class Operation_Merge extends Operation {
  const Operation_Merge({this.mint, required this.amount}): super._();
  

 final  String? mint;
 final  BigInt amount;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Operation_MergeCopyWith<Operation_Merge> get copyWith => _$Operation_MergeCopyWithImpl<Operation_Merge>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Operation_Merge&&(identical(other.mint, mint) || other.mint == mint)&&(identical(other.amount, amount) || other.amount == amount));
}


@override
int get hashCode {
    return Object.hash(runtimeType,mint,amount);
}

@override
String toString() {
    return 'Operation.merge(mint: $mint, amount: $amount)';
}


}

/// @nodoc
abstract mixin class $Operation_MergeCopyWith<$Res> implements $OperationCopyWith<$Res> {
  factory $Operation_MergeCopyWith(Operation_Merge value, $Res Function(Operation_Merge) _then) = _$Operation_MergeCopyWithImpl;
@useResult
$Res call({
 String? mint, BigInt amount
});




}
/// @nodoc
class _$Operation_MergeCopyWithImpl<$Res>
    implements $Operation_MergeCopyWith<$Res> {
  _$Operation_MergeCopyWithImpl(this._self, this._then);

  final Operation_Merge _self;
  final $Res Function(Operation_Merge) _then;

/// Create a copy of Operation
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? mint = freezed,Object? amount = null,}) {
  return _then(Operation_Merge(
mint: freezed == mint ? _self.mint : mint // ignore: cast_nullable_to_non_nullable
as String?,amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc
mixin _$Payment {

 String get recipient; BigInt get amount;
/// Create a copy of Payment
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PaymentCopyWith<Payment> get copyWith => _$PaymentCopyWithImpl<Payment>(this as Payment, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as Payment;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is Payment&&(identical(other.recipient, _this.recipient) || other.recipient == _this.recipient)&&(identical(other.amount, _this.amount) || other.amount == _this.amount));
}


@override
int get hashCode {
  final _this = this as Payment;
  return Object.hash(runtimeType,_this.recipient,_this.amount);
}

@override
String toString() {
  final _this = this as Payment;
  return 'Payment(recipient: ${_this.recipient}, amount: ${_this.amount})';
}


}

/// @nodoc
abstract mixin class $PaymentCopyWith<$Res>  {
  factory $PaymentCopyWith(Payment value, $Res Function(Payment) _then) = _$PaymentCopyWithImpl;
@useResult
$Res call({
 String recipient, BigInt amount
});




}
/// @nodoc
class _$PaymentCopyWithImpl<$Res>
    implements $PaymentCopyWith<$Res> {
  _$PaymentCopyWithImpl(this._self, this._then);

  final Payment _self;
  final $Res Function(Payment) _then;

/// Create a copy of Payment
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? recipient = null,Object? amount = null,}) {
  return _then(_self.copyWith(
recipient: null == recipient ? _self.recipient : recipient // ignore: cast_nullable_to_non_nullable
as String,amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}

}


/// Adds pattern-matching-related methods to [Payment].
extension PaymentPatterns on Payment {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( Payment_Private value)?  private,TResult Function( Payment_Public value)?  public,required TResult orElse(),}){
final _that = this;
switch (_that) {
case Payment_Private() when private != null:
return private(_that);case Payment_Public() when public != null:
return public(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( Payment_Private value)  private,required TResult Function( Payment_Public value)  public,}){
final _that = this;
switch (_that) {
case Payment_Private():
return private(_that);case Payment_Public():
return public(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( Payment_Private value)?  private,TResult? Function( Payment_Public value)?  public,}){
final _that = this;
switch (_that) {
case Payment_Private() when private != null:
return private(_that);case Payment_Public() when public != null:
return public(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String recipient,  BigInt amount)?  private,TResult Function( String recipient,  BigInt amount)?  public,required TResult orElse(),}) {final _that = this;
switch (_that) {
case Payment_Private() when private != null:
return private(_that.recipient,_that.amount);case Payment_Public() when public != null:
return public(_that.recipient,_that.amount);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String recipient,  BigInt amount)  private,required TResult Function( String recipient,  BigInt amount)  public,}) {final _that = this;
switch (_that) {
case Payment_Private():
return private(_that.recipient,_that.amount);case Payment_Public():
return public(_that.recipient,_that.amount);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String recipient,  BigInt amount)?  private,TResult? Function( String recipient,  BigInt amount)?  public,}) {final _that = this;
switch (_that) {
case Payment_Private() when private != null:
return private(_that.recipient,_that.amount);case Payment_Public() when public != null:
return public(_that.recipient,_that.amount);case _:
  return null;

}
}

}

/// @nodoc


class Payment_Private extends Payment {
  const Payment_Private({required this.recipient, required this.amount}): super._();
  

@override final  String recipient;
@override final  BigInt amount;

/// Create a copy of Payment
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Payment_PrivateCopyWith<Payment_Private> get copyWith => _$Payment_PrivateCopyWithImpl<Payment_Private>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Payment_Private&&(identical(other.recipient, recipient) || other.recipient == recipient)&&(identical(other.amount, amount) || other.amount == amount));
}


@override
int get hashCode {
    return Object.hash(runtimeType,recipient,amount);
}

@override
String toString() {
    return 'Payment.private(recipient: $recipient, amount: $amount)';
}


}

/// @nodoc
abstract mixin class $Payment_PrivateCopyWith<$Res> implements $PaymentCopyWith<$Res> {
  factory $Payment_PrivateCopyWith(Payment_Private value, $Res Function(Payment_Private) _then) = _$Payment_PrivateCopyWithImpl;
@override @useResult
$Res call({
 String recipient, BigInt amount
});




}
/// @nodoc
class _$Payment_PrivateCopyWithImpl<$Res>
    implements $Payment_PrivateCopyWith<$Res> {
  _$Payment_PrivateCopyWithImpl(this._self, this._then);

  final Payment_Private _self;
  final $Res Function(Payment_Private) _then;

/// Create a copy of Payment
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? recipient = null,Object? amount = null,}) {
  return _then(Payment_Private(
recipient: null == recipient ? _self.recipient : recipient // ignore: cast_nullable_to_non_nullable
as String,amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class Payment_Public extends Payment {
  const Payment_Public({required this.recipient, required this.amount}): super._();
  

@override final  String recipient;
@override final  BigInt amount;

/// Create a copy of Payment
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$Payment_PublicCopyWith<Payment_Public> get copyWith => _$Payment_PublicCopyWithImpl<Payment_Public>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is Payment_Public&&(identical(other.recipient, recipient) || other.recipient == recipient)&&(identical(other.amount, amount) || other.amount == amount));
}


@override
int get hashCode {
    return Object.hash(runtimeType,recipient,amount);
}

@override
String toString() {
    return 'Payment.public(recipient: $recipient, amount: $amount)';
}


}

/// @nodoc
abstract mixin class $Payment_PublicCopyWith<$Res> implements $PaymentCopyWith<$Res> {
  factory $Payment_PublicCopyWith(Payment_Public value, $Res Function(Payment_Public) _then) = _$Payment_PublicCopyWithImpl;
@override @useResult
$Res call({
 String recipient, BigInt amount
});




}
/// @nodoc
class _$Payment_PublicCopyWithImpl<$Res>
    implements $Payment_PublicCopyWith<$Res> {
  _$Payment_PublicCopyWithImpl(this._self, this._then);

  final Payment_Public _self;
  final $Res Function(Payment_Public) _then;

/// Create a copy of Payment
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? recipient = null,Object? amount = null,}) {
  return _then(Payment_Public(
recipient: null == recipient ? _self.recipient : recipient // ignore: cast_nullable_to_non_nullable
as String,amount: null == amount ? _self.amount : amount // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc
mixin _$PendingStatus {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PendingStatus);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PendingStatus()';
}


}

/// @nodoc
class $PendingStatusCopyWith<$Res>  {
$PendingStatusCopyWith(PendingStatus _, $Res Function(PendingStatus) __);
}


/// Adds pattern-matching-related methods to [PendingStatus].
extension PendingStatusPatterns on PendingStatus {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( PendingStatus_Prepared value)?  prepared,TResult Function( PendingStatus_External value)?  external_,TResult Function( PendingStatus_Submitted value)?  submitted,TResult Function( PendingStatus_Confirmed value)?  confirmed,required TResult orElse(),}){
final _that = this;
switch (_that) {
case PendingStatus_Prepared() when prepared != null:
return prepared(_that);case PendingStatus_External() when external_ != null:
return external_(_that);case PendingStatus_Submitted() when submitted != null:
return submitted(_that);case PendingStatus_Confirmed() when confirmed != null:
return confirmed(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( PendingStatus_Prepared value)  prepared,required TResult Function( PendingStatus_External value)  external_,required TResult Function( PendingStatus_Submitted value)  submitted,required TResult Function( PendingStatus_Confirmed value)  confirmed,}){
final _that = this;
switch (_that) {
case PendingStatus_Prepared():
return prepared(_that);case PendingStatus_External():
return external_(_that);case PendingStatus_Submitted():
return submitted(_that);case PendingStatus_Confirmed():
return confirmed(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( PendingStatus_Prepared value)?  prepared,TResult? Function( PendingStatus_External value)?  external_,TResult? Function( PendingStatus_Submitted value)?  submitted,TResult? Function( PendingStatus_Confirmed value)?  confirmed,}){
final _that = this;
switch (_that) {
case PendingStatus_Prepared() when prepared != null:
return prepared(_that);case PendingStatus_External() when external_ != null:
return external_(_that);case PendingStatus_Submitted() when submitted != null:
return submitted(_that);case PendingStatus_Confirmed() when confirmed != null:
return confirmed(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  prepared,TResult Function()?  external_,TResult Function( String signature)?  submitted,TResult Function( String signature,  BigInt slot)?  confirmed,required TResult orElse(),}) {final _that = this;
switch (_that) {
case PendingStatus_Prepared() when prepared != null:
return prepared();case PendingStatus_External() when external_ != null:
return external_();case PendingStatus_Submitted() when submitted != null:
return submitted(_that.signature);case PendingStatus_Confirmed() when confirmed != null:
return confirmed(_that.signature,_that.slot);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  prepared,required TResult Function()  external_,required TResult Function( String signature)  submitted,required TResult Function( String signature,  BigInt slot)  confirmed,}) {final _that = this;
switch (_that) {
case PendingStatus_Prepared():
return prepared();case PendingStatus_External():
return external_();case PendingStatus_Submitted():
return submitted(_that.signature);case PendingStatus_Confirmed():
return confirmed(_that.signature,_that.slot);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  prepared,TResult? Function()?  external_,TResult? Function( String signature)?  submitted,TResult? Function( String signature,  BigInt slot)?  confirmed,}) {final _that = this;
switch (_that) {
case PendingStatus_Prepared() when prepared != null:
return prepared();case PendingStatus_External() when external_ != null:
return external_();case PendingStatus_Submitted() when submitted != null:
return submitted(_that.signature);case PendingStatus_Confirmed() when confirmed != null:
return confirmed(_that.signature,_that.slot);case _:
  return null;

}
}

}

/// @nodoc


class PendingStatus_Prepared extends PendingStatus {
  const PendingStatus_Prepared(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PendingStatus_Prepared);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PendingStatus.prepared()';
}


}




/// @nodoc


class PendingStatus_External extends PendingStatus {
  const PendingStatus_External(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PendingStatus_External);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'PendingStatus.external_()';
}


}




/// @nodoc


class PendingStatus_Submitted extends PendingStatus {
  const PendingStatus_Submitted({required this.signature}): super._();
  

 final  String signature;

/// Create a copy of PendingStatus
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PendingStatus_SubmittedCopyWith<PendingStatus_Submitted> get copyWith => _$PendingStatus_SubmittedCopyWithImpl<PendingStatus_Submitted>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PendingStatus_Submitted&&(identical(other.signature, signature) || other.signature == signature));
}


@override
int get hashCode {
    return Object.hash(runtimeType,signature);
}

@override
String toString() {
    return 'PendingStatus.submitted(signature: $signature)';
}


}

/// @nodoc
abstract mixin class $PendingStatus_SubmittedCopyWith<$Res> implements $PendingStatusCopyWith<$Res> {
  factory $PendingStatus_SubmittedCopyWith(PendingStatus_Submitted value, $Res Function(PendingStatus_Submitted) _then) = _$PendingStatus_SubmittedCopyWithImpl;
@useResult
$Res call({
 String signature
});




}
/// @nodoc
class _$PendingStatus_SubmittedCopyWithImpl<$Res>
    implements $PendingStatus_SubmittedCopyWith<$Res> {
  _$PendingStatus_SubmittedCopyWithImpl(this._self, this._then);

  final PendingStatus_Submitted _self;
  final $Res Function(PendingStatus_Submitted) _then;

/// Create a copy of PendingStatus
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? signature = null,}) {
  return _then(PendingStatus_Submitted(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class PendingStatus_Confirmed extends PendingStatus {
  const PendingStatus_Confirmed({required this.signature, required this.slot}): super._();
  

 final  String signature;
 final  BigInt slot;

/// Create a copy of PendingStatus
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PendingStatus_ConfirmedCopyWith<PendingStatus_Confirmed> get copyWith => _$PendingStatus_ConfirmedCopyWithImpl<PendingStatus_Confirmed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is PendingStatus_Confirmed&&(identical(other.signature, signature) || other.signature == signature)&&(identical(other.slot, slot) || other.slot == slot));
}


@override
int get hashCode {
    return Object.hash(runtimeType,signature,slot);
}

@override
String toString() {
    return 'PendingStatus.confirmed(signature: $signature, slot: $slot)';
}


}

/// @nodoc
abstract mixin class $PendingStatus_ConfirmedCopyWith<$Res> implements $PendingStatusCopyWith<$Res> {
  factory $PendingStatus_ConfirmedCopyWith(PendingStatus_Confirmed value, $Res Function(PendingStatus_Confirmed) _then) = _$PendingStatus_ConfirmedCopyWithImpl;
@useResult
$Res call({
 String signature, BigInt slot
});




}
/// @nodoc
class _$PendingStatus_ConfirmedCopyWithImpl<$Res>
    implements $PendingStatus_ConfirmedCopyWith<$Res> {
  _$PendingStatus_ConfirmedCopyWithImpl(this._self, this._then);

  final PendingStatus_Confirmed _self;
  final $Res Function(PendingStatus_Confirmed) _then;

/// Create a copy of PendingStatus
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? signature = null,Object? slot = null,}) {
  return _then(PendingStatus_Confirmed(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,slot: null == slot ? _self.slot : slot // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc
mixin _$RegistrationStatus {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RegistrationStatus);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RegistrationStatus()';
}


}

/// @nodoc
class $RegistrationStatusCopyWith<$Res>  {
$RegistrationStatusCopyWith(RegistrationStatus _, $Res Function(RegistrationStatus) __);
}


/// Adds pattern-matching-related methods to [RegistrationStatus].
extension RegistrationStatusPatterns on RegistrationStatus {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( RegistrationStatus_NotRegistered value)?  notRegistered,TResult Function( RegistrationStatus_Registered value)?  registered,TResult Function( RegistrationStatus_Conflict value)?  conflict,required TResult orElse(),}){
final _that = this;
switch (_that) {
case RegistrationStatus_NotRegistered() when notRegistered != null:
return notRegistered(_that);case RegistrationStatus_Registered() when registered != null:
return registered(_that);case RegistrationStatus_Conflict() when conflict != null:
return conflict(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( RegistrationStatus_NotRegistered value)  notRegistered,required TResult Function( RegistrationStatus_Registered value)  registered,required TResult Function( RegistrationStatus_Conflict value)  conflict,}){
final _that = this;
switch (_that) {
case RegistrationStatus_NotRegistered():
return notRegistered(_that);case RegistrationStatus_Registered():
return registered(_that);case RegistrationStatus_Conflict():
return conflict(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( RegistrationStatus_NotRegistered value)?  notRegistered,TResult? Function( RegistrationStatus_Registered value)?  registered,TResult? Function( RegistrationStatus_Conflict value)?  conflict,}){
final _that = this;
switch (_that) {
case RegistrationStatus_NotRegistered() when notRegistered != null:
return notRegistered(_that);case RegistrationStatus_Registered() when registered != null:
return registered(_that);case RegistrationStatus_Conflict() when conflict != null:
return conflict(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  notRegistered,TResult Function( bool mergingEnabled)?  registered,TResult Function()?  conflict,required TResult orElse(),}) {final _that = this;
switch (_that) {
case RegistrationStatus_NotRegistered() when notRegistered != null:
return notRegistered();case RegistrationStatus_Registered() when registered != null:
return registered(_that.mergingEnabled);case RegistrationStatus_Conflict() when conflict != null:
return conflict();case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  notRegistered,required TResult Function( bool mergingEnabled)  registered,required TResult Function()  conflict,}) {final _that = this;
switch (_that) {
case RegistrationStatus_NotRegistered():
return notRegistered();case RegistrationStatus_Registered():
return registered(_that.mergingEnabled);case RegistrationStatus_Conflict():
return conflict();}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  notRegistered,TResult? Function( bool mergingEnabled)?  registered,TResult? Function()?  conflict,}) {final _that = this;
switch (_that) {
case RegistrationStatus_NotRegistered() when notRegistered != null:
return notRegistered();case RegistrationStatus_Registered() when registered != null:
return registered(_that.mergingEnabled);case RegistrationStatus_Conflict() when conflict != null:
return conflict();case _:
  return null;

}
}

}

/// @nodoc


class RegistrationStatus_NotRegistered extends RegistrationStatus {
  const RegistrationStatus_NotRegistered(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RegistrationStatus_NotRegistered);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RegistrationStatus.notRegistered()';
}


}




/// @nodoc


class RegistrationStatus_Registered extends RegistrationStatus {
  const RegistrationStatus_Registered({required this.mergingEnabled}): super._();
  

 final  bool mergingEnabled;

/// Create a copy of RegistrationStatus
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$RegistrationStatus_RegisteredCopyWith<RegistrationStatus_Registered> get copyWith => _$RegistrationStatus_RegisteredCopyWithImpl<RegistrationStatus_Registered>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RegistrationStatus_Registered&&(identical(other.mergingEnabled, mergingEnabled) || other.mergingEnabled == mergingEnabled));
}


@override
int get hashCode {
    return Object.hash(runtimeType,mergingEnabled);
}

@override
String toString() {
    return 'RegistrationStatus.registered(mergingEnabled: $mergingEnabled)';
}


}

/// @nodoc
abstract mixin class $RegistrationStatus_RegisteredCopyWith<$Res> implements $RegistrationStatusCopyWith<$Res> {
  factory $RegistrationStatus_RegisteredCopyWith(RegistrationStatus_Registered value, $Res Function(RegistrationStatus_Registered) _then) = _$RegistrationStatus_RegisteredCopyWithImpl;
@useResult
$Res call({
 bool mergingEnabled
});




}
/// @nodoc
class _$RegistrationStatus_RegisteredCopyWithImpl<$Res>
    implements $RegistrationStatus_RegisteredCopyWith<$Res> {
  _$RegistrationStatus_RegisteredCopyWithImpl(this._self, this._then);

  final RegistrationStatus_Registered _self;
  final $Res Function(RegistrationStatus_Registered) _then;

/// Create a copy of RegistrationStatus
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? mergingEnabled = null,}) {
  return _then(RegistrationStatus_Registered(
mergingEnabled: null == mergingEnabled ? _self.mergingEnabled : mergingEnabled // ignore: cast_nullable_to_non_nullable
as bool,
  ));
}


}

/// @nodoc


class RegistrationStatus_Conflict extends RegistrationStatus {
  const RegistrationStatus_Conflict(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is RegistrationStatus_Conflict);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'RegistrationStatus.conflict()';
}


}




/// @nodoc
mixin _$TransactionOutcome {

 String get signature;
/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransactionOutcomeCopyWith<TransactionOutcome> get copyWith => _$TransactionOutcomeCopyWithImpl<TransactionOutcome>(this as TransactionOutcome, _$identity);



@override
bool operator ==(Object other) {
  final _this = this as TransactionOutcome;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TransactionOutcome&&(identical(other.signature, _this.signature) || other.signature == _this.signature));
}


@override
int get hashCode {
  final _this = this as TransactionOutcome;
  return Object.hash(runtimeType,_this.signature);
}

@override
String toString() {
  final _this = this as TransactionOutcome;
  return 'TransactionOutcome(signature: ${_this.signature})';
}


}

/// @nodoc
abstract mixin class $TransactionOutcomeCopyWith<$Res>  {
  factory $TransactionOutcomeCopyWith(TransactionOutcome value, $Res Function(TransactionOutcome) _then) = _$TransactionOutcomeCopyWithImpl;
@useResult
$Res call({
 String signature
});




}
/// @nodoc
class _$TransactionOutcomeCopyWithImpl<$Res>
    implements $TransactionOutcomeCopyWith<$Res> {
  _$TransactionOutcomeCopyWithImpl(this._self, this._then);

  final TransactionOutcome _self;
  final $Res Function(TransactionOutcome) _then;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? signature = null,}) {
  return _then(_self.copyWith(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [TransactionOutcome].
extension TransactionOutcomePatterns on TransactionOutcome {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( TransactionOutcome_Confirmed value)?  confirmed,TResult Function( TransactionOutcome_Indexed value)?  indexed,TResult Function( TransactionOutcome_PendingIndexing value)?  pendingIndexing,TResult Function( TransactionOutcome_Unknown value)?  unknown,required TResult orElse(),}){
final _that = this;
switch (_that) {
case TransactionOutcome_Confirmed() when confirmed != null:
return confirmed(_that);case TransactionOutcome_Indexed() when indexed != null:
return indexed(_that);case TransactionOutcome_PendingIndexing() when pendingIndexing != null:
return pendingIndexing(_that);case TransactionOutcome_Unknown() when unknown != null:
return unknown(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( TransactionOutcome_Confirmed value)  confirmed,required TResult Function( TransactionOutcome_Indexed value)  indexed,required TResult Function( TransactionOutcome_PendingIndexing value)  pendingIndexing,required TResult Function( TransactionOutcome_Unknown value)  unknown,}){
final _that = this;
switch (_that) {
case TransactionOutcome_Confirmed():
return confirmed(_that);case TransactionOutcome_Indexed():
return indexed(_that);case TransactionOutcome_PendingIndexing():
return pendingIndexing(_that);case TransactionOutcome_Unknown():
return unknown(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( TransactionOutcome_Confirmed value)?  confirmed,TResult? Function( TransactionOutcome_Indexed value)?  indexed,TResult? Function( TransactionOutcome_PendingIndexing value)?  pendingIndexing,TResult? Function( TransactionOutcome_Unknown value)?  unknown,}){
final _that = this;
switch (_that) {
case TransactionOutcome_Confirmed() when confirmed != null:
return confirmed(_that);case TransactionOutcome_Indexed() when indexed != null:
return indexed(_that);case TransactionOutcome_PendingIndexing() when pendingIndexing != null:
return pendingIndexing(_that);case TransactionOutcome_Unknown() when unknown != null:
return unknown(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String signature,  BigInt slot)?  confirmed,TResult Function( String signature,  BigInt slot)?  indexed,TResult Function( String signature,  BigInt slot)?  pendingIndexing,TResult Function( String signature,  String reason)?  unknown,required TResult orElse(),}) {final _that = this;
switch (_that) {
case TransactionOutcome_Confirmed() when confirmed != null:
return confirmed(_that.signature,_that.slot);case TransactionOutcome_Indexed() when indexed != null:
return indexed(_that.signature,_that.slot);case TransactionOutcome_PendingIndexing() when pendingIndexing != null:
return pendingIndexing(_that.signature,_that.slot);case TransactionOutcome_Unknown() when unknown != null:
return unknown(_that.signature,_that.reason);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String signature,  BigInt slot)  confirmed,required TResult Function( String signature,  BigInt slot)  indexed,required TResult Function( String signature,  BigInt slot)  pendingIndexing,required TResult Function( String signature,  String reason)  unknown,}) {final _that = this;
switch (_that) {
case TransactionOutcome_Confirmed():
return confirmed(_that.signature,_that.slot);case TransactionOutcome_Indexed():
return indexed(_that.signature,_that.slot);case TransactionOutcome_PendingIndexing():
return pendingIndexing(_that.signature,_that.slot);case TransactionOutcome_Unknown():
return unknown(_that.signature,_that.reason);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String signature,  BigInt slot)?  confirmed,TResult? Function( String signature,  BigInt slot)?  indexed,TResult? Function( String signature,  BigInt slot)?  pendingIndexing,TResult? Function( String signature,  String reason)?  unknown,}) {final _that = this;
switch (_that) {
case TransactionOutcome_Confirmed() when confirmed != null:
return confirmed(_that.signature,_that.slot);case TransactionOutcome_Indexed() when indexed != null:
return indexed(_that.signature,_that.slot);case TransactionOutcome_PendingIndexing() when pendingIndexing != null:
return pendingIndexing(_that.signature,_that.slot);case TransactionOutcome_Unknown() when unknown != null:
return unknown(_that.signature,_that.reason);case _:
  return null;

}
}

}

/// @nodoc


class TransactionOutcome_Confirmed extends TransactionOutcome {
  const TransactionOutcome_Confirmed({required this.signature, required this.slot}): super._();
  

@override final  String signature;
 final  BigInt slot;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransactionOutcome_ConfirmedCopyWith<TransactionOutcome_Confirmed> get copyWith => _$TransactionOutcome_ConfirmedCopyWithImpl<TransactionOutcome_Confirmed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TransactionOutcome_Confirmed&&(identical(other.signature, signature) || other.signature == signature)&&(identical(other.slot, slot) || other.slot == slot));
}


@override
int get hashCode {
    return Object.hash(runtimeType,signature,slot);
}

@override
String toString() {
    return 'TransactionOutcome.confirmed(signature: $signature, slot: $slot)';
}


}

/// @nodoc
abstract mixin class $TransactionOutcome_ConfirmedCopyWith<$Res> implements $TransactionOutcomeCopyWith<$Res> {
  factory $TransactionOutcome_ConfirmedCopyWith(TransactionOutcome_Confirmed value, $Res Function(TransactionOutcome_Confirmed) _then) = _$TransactionOutcome_ConfirmedCopyWithImpl;
@override @useResult
$Res call({
 String signature, BigInt slot
});




}
/// @nodoc
class _$TransactionOutcome_ConfirmedCopyWithImpl<$Res>
    implements $TransactionOutcome_ConfirmedCopyWith<$Res> {
  _$TransactionOutcome_ConfirmedCopyWithImpl(this._self, this._then);

  final TransactionOutcome_Confirmed _self;
  final $Res Function(TransactionOutcome_Confirmed) _then;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? signature = null,Object? slot = null,}) {
  return _then(TransactionOutcome_Confirmed(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,slot: null == slot ? _self.slot : slot // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class TransactionOutcome_Indexed extends TransactionOutcome {
  const TransactionOutcome_Indexed({required this.signature, required this.slot}): super._();
  

@override final  String signature;
 final  BigInt slot;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransactionOutcome_IndexedCopyWith<TransactionOutcome_Indexed> get copyWith => _$TransactionOutcome_IndexedCopyWithImpl<TransactionOutcome_Indexed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TransactionOutcome_Indexed&&(identical(other.signature, signature) || other.signature == signature)&&(identical(other.slot, slot) || other.slot == slot));
}


@override
int get hashCode {
    return Object.hash(runtimeType,signature,slot);
}

@override
String toString() {
    return 'TransactionOutcome.indexed(signature: $signature, slot: $slot)';
}


}

/// @nodoc
abstract mixin class $TransactionOutcome_IndexedCopyWith<$Res> implements $TransactionOutcomeCopyWith<$Res> {
  factory $TransactionOutcome_IndexedCopyWith(TransactionOutcome_Indexed value, $Res Function(TransactionOutcome_Indexed) _then) = _$TransactionOutcome_IndexedCopyWithImpl;
@override @useResult
$Res call({
 String signature, BigInt slot
});




}
/// @nodoc
class _$TransactionOutcome_IndexedCopyWithImpl<$Res>
    implements $TransactionOutcome_IndexedCopyWith<$Res> {
  _$TransactionOutcome_IndexedCopyWithImpl(this._self, this._then);

  final TransactionOutcome_Indexed _self;
  final $Res Function(TransactionOutcome_Indexed) _then;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? signature = null,Object? slot = null,}) {
  return _then(TransactionOutcome_Indexed(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,slot: null == slot ? _self.slot : slot // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class TransactionOutcome_PendingIndexing extends TransactionOutcome {
  const TransactionOutcome_PendingIndexing({required this.signature, required this.slot}): super._();
  

@override final  String signature;
 final  BigInt slot;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransactionOutcome_PendingIndexingCopyWith<TransactionOutcome_PendingIndexing> get copyWith => _$TransactionOutcome_PendingIndexingCopyWithImpl<TransactionOutcome_PendingIndexing>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TransactionOutcome_PendingIndexing&&(identical(other.signature, signature) || other.signature == signature)&&(identical(other.slot, slot) || other.slot == slot));
}


@override
int get hashCode {
    return Object.hash(runtimeType,signature,slot);
}

@override
String toString() {
    return 'TransactionOutcome.pendingIndexing(signature: $signature, slot: $slot)';
}


}

/// @nodoc
abstract mixin class $TransactionOutcome_PendingIndexingCopyWith<$Res> implements $TransactionOutcomeCopyWith<$Res> {
  factory $TransactionOutcome_PendingIndexingCopyWith(TransactionOutcome_PendingIndexing value, $Res Function(TransactionOutcome_PendingIndexing) _then) = _$TransactionOutcome_PendingIndexingCopyWithImpl;
@override @useResult
$Res call({
 String signature, BigInt slot
});




}
/// @nodoc
class _$TransactionOutcome_PendingIndexingCopyWithImpl<$Res>
    implements $TransactionOutcome_PendingIndexingCopyWith<$Res> {
  _$TransactionOutcome_PendingIndexingCopyWithImpl(this._self, this._then);

  final TransactionOutcome_PendingIndexing _self;
  final $Res Function(TransactionOutcome_PendingIndexing) _then;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? signature = null,Object? slot = null,}) {
  return _then(TransactionOutcome_PendingIndexing(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,slot: null == slot ? _self.slot : slot // ignore: cast_nullable_to_non_nullable
as BigInt,
  ));
}


}

/// @nodoc


class TransactionOutcome_Unknown extends TransactionOutcome {
  const TransactionOutcome_Unknown({required this.signature, required this.reason}): super._();
  

@override final  String signature;
 final  String reason;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransactionOutcome_UnknownCopyWith<TransactionOutcome_Unknown> get copyWith => _$TransactionOutcome_UnknownCopyWithImpl<TransactionOutcome_Unknown>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TransactionOutcome_Unknown&&(identical(other.signature, signature) || other.signature == signature)&&(identical(other.reason, reason) || other.reason == reason));
}


@override
int get hashCode {
    return Object.hash(runtimeType,signature,reason);
}

@override
String toString() {
    return 'TransactionOutcome.unknown(signature: $signature, reason: $reason)';
}


}

/// @nodoc
abstract mixin class $TransactionOutcome_UnknownCopyWith<$Res> implements $TransactionOutcomeCopyWith<$Res> {
  factory $TransactionOutcome_UnknownCopyWith(TransactionOutcome_Unknown value, $Res Function(TransactionOutcome_Unknown) _then) = _$TransactionOutcome_UnknownCopyWithImpl;
@override @useResult
$Res call({
 String signature, String reason
});




}
/// @nodoc
class _$TransactionOutcome_UnknownCopyWithImpl<$Res>
    implements $TransactionOutcome_UnknownCopyWith<$Res> {
  _$TransactionOutcome_UnknownCopyWithImpl(this._self, this._then);

  final TransactionOutcome_Unknown _self;
  final $Res Function(TransactionOutcome_Unknown) _then;

/// Create a copy of TransactionOutcome
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? signature = null,Object? reason = null,}) {
  return _then(TransactionOutcome_Unknown(
signature: null == signature ? _self.signature : signature // ignore: cast_nullable_to_non_nullable
as String,reason: null == reason ? _self.reason : reason // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
