// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'transport.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$TransportOutcome {

 Object get field0;



@override
bool operator ==(Object other) {
  final _this = this as TransportOutcome;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is TransportOutcome&&const DeepCollectionEquality().equals(other.field0, _this.field0));
}


@override
int get hashCode {
  final _this = this as TransportOutcome;
  return Object.hash(runtimeType,const DeepCollectionEquality().hash(_this.field0));
}

@override
String toString() {
  final _this = this as TransportOutcome;
  return 'TransportOutcome(field0: ${_this.field0})';
}


}

/// @nodoc
class $TransportOutcomeCopyWith<$Res>  {
$TransportOutcomeCopyWith(TransportOutcome _, $Res Function(TransportOutcome) __);
}


/// Adds pattern-matching-related methods to [TransportOutcome].
extension TransportOutcomePatterns on TransportOutcome {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( TransportOutcome_Response value)?  response,TResult Function( TransportOutcome_Failure value)?  failure,required TResult orElse(),}){
final _that = this;
switch (_that) {
case TransportOutcome_Response() when response != null:
return response(_that);case TransportOutcome_Failure() when failure != null:
return failure(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( TransportOutcome_Response value)  response,required TResult Function( TransportOutcome_Failure value)  failure,}){
final _that = this;
switch (_that) {
case TransportOutcome_Response():
return response(_that);case TransportOutcome_Failure():
return failure(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( TransportOutcome_Response value)?  response,TResult? Function( TransportOutcome_Failure value)?  failure,}){
final _that = this;
switch (_that) {
case TransportOutcome_Response() when response != null:
return response(_that);case TransportOutcome_Failure() when failure != null:
return failure(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( TransportResponse field0)?  response,TResult Function( TransportFailure field0)?  failure,required TResult orElse(),}) {final _that = this;
switch (_that) {
case TransportOutcome_Response() when response != null:
return response(_that.field0);case TransportOutcome_Failure() when failure != null:
return failure(_that.field0);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( TransportResponse field0)  response,required TResult Function( TransportFailure field0)  failure,}) {final _that = this;
switch (_that) {
case TransportOutcome_Response():
return response(_that.field0);case TransportOutcome_Failure():
return failure(_that.field0);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( TransportResponse field0)?  response,TResult? Function( TransportFailure field0)?  failure,}) {final _that = this;
switch (_that) {
case TransportOutcome_Response() when response != null:
return response(_that.field0);case TransportOutcome_Failure() when failure != null:
return failure(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class TransportOutcome_Response extends TransportOutcome {
  const TransportOutcome_Response(this.field0): super._();
  

@override final  TransportResponse field0;

/// Create a copy of TransportOutcome
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransportOutcome_ResponseCopyWith<TransportOutcome_Response> get copyWith => _$TransportOutcome_ResponseCopyWithImpl<TransportOutcome_Response>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TransportOutcome_Response&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'TransportOutcome.response(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $TransportOutcome_ResponseCopyWith<$Res> implements $TransportOutcomeCopyWith<$Res> {
  factory $TransportOutcome_ResponseCopyWith(TransportOutcome_Response value, $Res Function(TransportOutcome_Response) _then) = _$TransportOutcome_ResponseCopyWithImpl;
@useResult
$Res call({
 TransportResponse field0
});




}
/// @nodoc
class _$TransportOutcome_ResponseCopyWithImpl<$Res>
    implements $TransportOutcome_ResponseCopyWith<$Res> {
  _$TransportOutcome_ResponseCopyWithImpl(this._self, this._then);

  final TransportOutcome_Response _self;
  final $Res Function(TransportOutcome_Response) _then;

/// Create a copy of TransportOutcome
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(TransportOutcome_Response(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as TransportResponse,
  ));
}


}

/// @nodoc


class TransportOutcome_Failure extends TransportOutcome {
  const TransportOutcome_Failure(this.field0): super._();
  

@override final  TransportFailure field0;

/// Create a copy of TransportOutcome
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TransportOutcome_FailureCopyWith<TransportOutcome_Failure> get copyWith => _$TransportOutcome_FailureCopyWithImpl<TransportOutcome_Failure>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TransportOutcome_Failure&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'TransportOutcome.failure(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $TransportOutcome_FailureCopyWith<$Res> implements $TransportOutcomeCopyWith<$Res> {
  factory $TransportOutcome_FailureCopyWith(TransportOutcome_Failure value, $Res Function(TransportOutcome_Failure) _then) = _$TransportOutcome_FailureCopyWithImpl;
@useResult
$Res call({
 TransportFailure field0
});




}
/// @nodoc
class _$TransportOutcome_FailureCopyWithImpl<$Res>
    implements $TransportOutcome_FailureCopyWith<$Res> {
  _$TransportOutcome_FailureCopyWithImpl(this._self, this._then);

  final TransportOutcome_Failure _self;
  final $Res Function(TransportOutcome_Failure) _then;

/// Create a copy of TransportOutcome
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(TransportOutcome_Failure(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as TransportFailure,
  ));
}


}

// dart format on
