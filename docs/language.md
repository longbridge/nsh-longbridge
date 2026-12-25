# Why Rust

The library is written in Rust and exported to TSX as an nshm native module. This page records why, what it costs,
and what would reopen the decision.

## The deciding reason

NSH calls across languages in one direction only. TSX imports Rust components: the library registers them with
`#[native_module]` and their TypeScript declarations are generated from the Rust types. Rust cannot place a TSX
component in its own `view()` tree. A Rust app can load TSX, but only as whole screens in an `AppView`, carrying
QuickJS to run them.

So a Rust library reaches both kinds of UI, and a TSX library reaches only the parts written in TSX:

| Where the UI is written | Rust library | TSX library |
|---|---|---|
| A TSX app, or TSX screens in a Rust app | Yes | Yes |
| Rust UI (a Rust app, or a Rust root embedded in a GPUI or desktop host) | Yes | No: a second implementation, or rewrite that UI in TSX |
| A Rust app with no QuickJS | Yes | Only by adding QuickJS |

One implementation serves every app, and the tests check it both ways (`from_tsx_*` and `from_rust_*`).

## What did not decide it

- **Platforms.** TSX and Rust both run on iOS, Android, the desktops and the web, drawn by the same native views. A
  TSX library would work on phones too.
- **Theming.** Derived token defaults and `ThemeScope` are built in Rust here because NSH core has no per-subtree
  tokens, but a TSX library could build the same with context. Built that way, Rust UI could not use them, which is
  the deciding reason again.

## What it costs

- **No over-the-air fixes.** An OTA package carries TSX only; a change to the app's Rust code, this library included,
  ships in a new app build (NSH's OTA docs). Base components change rarely, and these soften it:
  - The look is tokens: a theme JSON applied with `setTheme` can ship over the air, so colors, radii and spacing
    change without a build.
  - Every part takes `class` and `style`, so a TSX screen can override a visual fault until the next build.
  - A fault in behavior (a press that does nothing) has no such workaround and waits for an app release.
- **Version skew.** An OTA screen written against a newer version of this library can use a prop the installed build
  lacks. A release line (`0.2.x`) only adds to the public API, which keeps old screens working on new builds but not
  new screens on old builds: write OTA screens against the oldest build in the field.
- **Slower iteration.** Changes need a rebuild, with no hot update. The gallery is TSX with live token editing, so
  most visual tuning needs no rebuild.
- **A higher bar for contributors.** Rust is harder to write than TSX for many contributors and tools; users of the
  library see only the generated TypeScript.

## Where each language goes

- Base components (this library): Rust.
- The gallery, examples and app screens: TSX, for hot updates and OTA.
- Domain components, in their own packages: TSX when only TSX apps use them, Rust when Rust UI needs them too.

## When to revisit

If no Rust UI will ever use the library, the deciding reason is gone and TSX gains hot updates and OTA fixes. The
remaining reason would be the cost of rewriting a working, tested library, so weigh that against those gains before
switching.
