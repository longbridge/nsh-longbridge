//! NSH's embedding runtime for iOS and Android with `nsh-longbridge` linked in.
//!
//! The library's components are Rust, so they are compiled into the host: a
//! package holds only the app's TSX, and its `import { Button } from
//! "nsh-longbridge"` finds the component only in a runtime that registers the
//! library. The SDK NSH builds (`NativeShell.xcframework`, `nsh.aar`)
//! registers `nsh/base` alone. This crate names the UI sets to register
//! instead; `cargo xtask ios-embed --runtime` and `android-embed --runtime`,
//! run in a checkout of NSH, build it in place of NSH's platform crate and
//! pack it with everything else of the SDK unchanged (`scripts/build.sh`).

#![cfg(any(target_os = "ios", target_os = "android"))]

use nsh_core::element::Registry;

/// The UI sets packages can import: all of `nsh/base`, which NSH's own SDK
/// registers, and the library with the icon modules its examples use. The
/// runtime does not check for duplicate names: each set's modules must
/// differ from the others'. A host that runs the same packages on another
/// platform registers the same sets there.
fn ui_sets() -> Vec<Registry> {
    vec![
        nsh_base::registry(),
        nsh_longbridge::registry(),
        nsh_icon::registry(),
        nsh_icon_lucide::registry(),
    ]
}

#[cfg(target_os = "ios")]
nsh_platform_ios::ui_sets!(ui_sets());

// `nsh-platform-android`'s library is named `nsh`.
#[cfg(target_os = "android")]
nsh::ui_sets!(ui_sets());
