# Embedding in iOS and Android apps

NSH's embedding SDK for iOS and Android with this library linked in: `NativeShell.xcframework` and `nsh.aar`, whose
packages can also `import { Button } from "nsh-ui"`. This directory holds only the runtime crate that names what
to link; NSH's own `cargo xtask ios-embed` and `android-embed` build and pack it (`--runtime`). What was built and run
is under "[What was verified](#what-was-verified)".

## Why

The library's components are Rust ([docs/language.md](../docs/language.md)), so they are compiled into the host. A
package holds only the app's TSX: a host that does not link and register the library cannot load a package that
imports it (`could not load module 'nsh-ui'`), and refuses a signed one that requires it
(``it needs `nsh-ui` 0.2.0 or a compatible newer version, which the host does not link``).

A Rust host registers the library's UI set itself. An iOS or Android app written in Swift or Kotlin takes NSH as a
prebuilt SDK, which registers `nsh/base` alone. For such an app NSH's xtask builds the SDK from a crate of the app's
choice in place of NSH's platform crate, and packs the rest unchanged: NSH's Swift module or Java runtime, manifest
and R8 rules, and its checks of the built library. This crate is that one crate.

## What is here

| Path | What |
|---|---|
| `Cargo.toml`, `Cargo.lock` | The crate, a Cargo workspace of its own: NSH's crates at one commit, the library by path, the icon modules |
| `src/lib.rs` | The UI sets, given to NSH's `ui_sets!` |
| `scripts/build.sh` | Runs NSH's xtask on this crate, in a checkout of NSH |

The library's `cargo test` and Clippy do not build this crate, and CI only formats it and checks its NSH commit
(`tests/embed.rs`). Whoever moves the library to another NSH, or changes this crate, builds it and runs it in a
simulator.

The runtime registers `nsh/base`, `nsh-ui`, `nsh-icon` and `nsh-icon-lucide` (`ui_sets()` in `src/lib.rs`),
read each time an engine starts: an app that shows no NSH view builds none of them. A host that runs the same packages
on another platform registers the same sets there; a package that imports a Rust nshm the runtime lacks does not load.

## Requirements

- A checkout of [NSH](https://github.com/longbridge/nsh) at the commit `Cargo.toml` names. The xtask packs that
  checkout's Swift and Java sources with this crate, and refuses a crate that takes NSH from another commit.
- Rust, with the targets to build:
  `rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-linux-android` (and `aarch64-apple-ios-macabi`,
  `x86_64-apple-ios`, `armv7-linux-androideabi`, `x86_64-linux-android` for the other slices).
- For iOS: macOS with Xcode. The frameworks' minimum iOS is 15.0.
- For Android: the SDK platform the xtask names, an NDK, and a JDK 17 or later. No Gradle.

## Build

```sh
git clone https://github.com/longbridge/nsh
git -C nsh checkout <the rev in Cargo.toml>
export NSH_CHECKOUT=$PWD/nsh

# NativeShell.xcframework: device and simulator, arm64.
embed/scripts/build.sh ios --no-catalyst --no-dev

# nsh.aar, one ABI.
embed/scripts/build.sh android --abi arm64-v8a --no-dev
```

The options are the xtask's, and `--help` after `ios` or `android` lists them. Without any, `ios` adds the Mac Catalyst
slice and `android` builds arm64-v8a, armeabi-v7a and x86_64, and both add the development runtime
(`NativeShellDev.xcframework`, `nsh-dev.aar`), which can load from a dev server. `--dynamic` makes dynamic iOS
frameworks, for an app that already links another Rust static library and fails to link with "Too many personality
routines for compact unwind".

The SDK is written to `nsh/embed/ios` and `nsh/embed/android` in this crate's Cargo target directory (`target/`, unless
`CARGO_TARGET_DIR` or a Cargo configuration moves it); the last line printed names it.

## In the app

- **iOS**: link `NativeShell.xcframework` where the app would link NSH's. The module is `NativeShell`, compiled from
  NSH's `NativeShell.swift` of that commit.
- **Android**: depend on `nsh.aar` where the app would on NSH's. The Java package is `com.longbridge.nsh`, compiled
  from NSH's sources of that commit.

There is nothing to register: the UI sets are in the binary. NSH's docs cover the rest: [iOS](https://nsh.dev/docs/ios/)
and [Android](https://nsh.dev/docs/android/).

Packages are built with the `nsh` CLI of the same NSH release: a bundle or package built by another does not load.

### The host profile

A host describes what it offers packages as a host profile: its runtime version, the Rust nshm it links and the
runtime parts built in. An app that fetches packages sends it to the service it fetches them from, which then offers
only packages the host can run. NSH's `NshTrust` gives it, as JSON:

```swift
import NativeShell

NshTrust.hostProfile
```

```kotlin
import com.longbridge.nsh.NshTrust

NshTrust.getHostProfile()
```

```json
{
  "runtime": "0.11.0",
  "nshm": [
    { "name": "nsh-ui", "version": "0.2.0" },
    { "name": "nsh-icon", "version": "0.2.6" },
    { "name": "nsh-icon-lucide", "version": "0.2.6" }
  ],
  "parts": ["crypto", "diff", "editor", "emoji-picker", "plot", "rich-editor", "term", "zlib"]
}
```

The versions are those of the linked crates. `nsh-icon-lucide`'s native module exports nothing (its icons are TSX,
bundled into the package that imports them), so no package depends on the version a host links. Whatever a host
reports, the runtime checks a signed package's requirements against the same profile when it opens the package
(`NshTrust.openPackage`), and refuses one it cannot run, naming what is missing.

### Themes and scale

The host's theme and scale reach the library's components as they reach any NSH app's. Overrides are a theme file's
`cssVars`: `theme` holds what both appearances share, `light` and `dark` the colors; numbers are written as strings.

```swift
try app.setThemeOverrides("""
{ "cssVars": {
    "theme": { "radius": "1.25rem", "menu-presentation": "1", "toast-placement": "1" },
    "light": { "primary": "#e11d48", "primary-foreground": "#ffffff" },
    "dark":  { "primary": "#fb7185", "primary-foreground": "#1c1917" } } }
""")
app.uiScale = 1.3
try app.setThemeOverrides(nil)   // back to the package's theme
```

On Android: `nsh.setThemeOverrides(json)` (`null` clears them) and `nsh.setUiScale(1.3f)`.

`menu-presentation` and `toast-placement` are host conventions ([docs/tokens.md](../docs/tokens.md), "Host
conventions"). Left unset on a phone, a menu rises from the bottom as a sheet and a toast shows at the bottom; `1`
makes the menu a popup at its trigger and puts the toast at the top center.

## Moving to another NSH

The crate builds against the nsh commit the library is tested with: the one the crates.io release its `Cargo.lock`
resolves was published from (the commit tagged with it: `v0.11.0` for `nsh-core` 0.11.0), or, while the library's
`Cargo.toml` has a `[patch.crates-io]` for nsh, the commit it names. `tests/embed.rs` requires one `nsh-core` in each
lock file and fails when `embed/Cargo.lock`'s is from another commit than the library's: the one its Git source names
when patched, else `git.sha1` of the published crate's `.cargo_vcs_info.json`. With the library's move:

1. Change every `rev` of nsh in `embed/Cargo.toml` (the dependencies, the two platform crates, `[patch.crates-io]`)
   to that commit: they are one commit.
2. Copy that commit's `Cargo.lock` over `embed/Cargo.lock` and run `cargo update --workspace` in `embed/`: it adds what
   is missing and keeps the third-party versions NSH's SDK is built with.
3. Check the checkout out at that commit, build both platforms, and run a package that imports the library in each.
   Update "[What was verified](#what-was-verified)" with what ran.

## Moving to another version of the library

The crate depends on the library by path: a build is of the library as it is in this checkout, and the profile takes
its version from the crate. A release sets `embed/Cargo.toml`'s version and both lock files with the library's
([AGENTS.md](../AGENTS.md), "Releasing"). An app rebuilds the SDK to take it.

A new Rust nshm for packages to import is a dependency in `Cargo.toml` and one more line of `ui_sets()`, on every
platform the packages run on.

## What to know before changing it

- **One `nsh-core`.** The library and the icon modules require nsh's crates from crates.io, the platform crates come
  from nsh's repository: `[patch.crates-io]` points the first at the second. Without it two copies are linked and
  their types do not match; the xtask refuses such a crate and names the one to patch.
- **The platform crates keep their default features**, as NSH's own SDK has them. The xtask turns on the ones of the
  build it makes (`embed` and `app-ui-sets` on iOS, `dev` for the development runtimes).
- **`ui_sets!` is called once per platform.** It defines a symbol of a fixed name, so a second call, here or in a crate
  linked in, fails to link.
- **Release profiles and the minimum iOS are NSH's**: the xtask passes its checkout's to the build. None belong here.

## What was verified

Before the library's rename to `nsh-ui`, and not again since: with NSH 0.11.0 (`02c8f4f`), the library's 0.2.0 and
`scripts/build.sh`, on an Apple silicon Mac with Xcode 27.3, in a
minimal host for each platform (Swift built with `swiftc`, Java with `aapt2` and `d8`) that loads a bundle built by the
0.11.0 `nsh` CLI which imports the library:

| | iOS 18.3 simulator (iPhone 16) | Android 14 emulator (arm64-v8a) |
|---|---|---|
| Built | device and simulator slices, arm64 (`--no-catalyst --no-dev`) | arm64-v8a (`--no-dev`) |
| `Button`, `Checkbox`, `Switch`, `Input`, `Tabs`, `Dialog`, `DropdownMenu`, a toast | drawn; opened by the host | drawn; `Button`, `Checkbox`, `Switch`, `Tabs` and `DropdownMenu` also pressed by touch |
| `NshTrust`'s host profile | the one above | the same |
| `setThemeOverrides` (`radius`, `primary`, `menu-presentation`, `toast-placement`), `uiScale` | `radius`, `menu-presentation` and the scale seen | all seen |
| A signed package that requires `nsh-ui` `^0.2.0`, through `NshTrust` | opened and run | opened and run |

The iOS device slice was linked into a host, not run. Not verified: a real device, the other slices and ABIs (Mac
Catalyst, x86_64, armeabi-v7a), the development runtimes, `--dynamic`, an Xcode or Gradle project, how much larger the
library makes an app, and the looks and feel of the components on a phone.
