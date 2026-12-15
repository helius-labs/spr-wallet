import 'rust/frb_generated.dart';

/// Load the native library. Call once before any other API of this package.
///
/// The bridge's default loader finds `libspr_mobile.so` on Android and
/// `spr_mobile.framework` (provided by this package's build hook) on iOS.
Future<void> initSprMobile() => RustLib.init();
