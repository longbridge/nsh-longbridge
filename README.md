# nsh-ui

[![crates.io](https://img.shields.io/crates/v/nsh-ui.svg)](https://crates.io/crates/nsh-ui)

The official UI library of [NSH](https://github.com/longbridge/nsh): styled components on `nsh/base`'s behavior, one
Rust implementation for TSX and Rust apps.

Every look is a design token, so one theme file restyles every component. The default is neutral, black on white;
the [style registry](#customize) has others to start from, the Longbridge colors among them, each optional.

See every component, and make a theme, in the [gallery](https://ui.nsh.dev/).

## Install

```sh
nsh add nsh-ui
```

```tsx
import { Button } from "nsh-ui";

<Button variant="outline">Save</Button>;
```

`nsh add` takes the newest release from [crates.io](https://crates.io/crates/nsh-ui), lists it in `nsh.json`
`"dependencies"` with that version as its requirement (`"nsh-ui": "^0.2.0"`) and pins it, with its checksum,
in `nsh.lock`; `nsh update` moves it to the newest release the requirement accepts. In a Rust app (`nsh.json`
`"rust"`), it also adds the crate to the app's `Cargo.toml` (`nsh-ui = "0.2.0"`); a Rust crate on its own
depends on it as any crate (`nsh-ui = "0.2"`), and either `use nsh_ui::*`. An app's own crate requires
nsh's crates by release (`nsh-core = "0.11"`), not by Git revision: the workspace `nsh` generates for the app takes the
library's from crates.io, and a Git `nsh-core` beside them links two copies. A TSX app whose own Rust does not use the
library needs no `nsh-ui` line in its `Cargo.toml`.

It requires NSH 0.11.0 or a later 0.11.x; for an older NSH, take the release line or the commit of its row in
[NSH versions](#nsh-versions). Within a release line (`0.2.x`) the public API only grows, but for a few recorded
changes, each with its migration ([docs/api-design.md](docs/api-design.md), "Exceptions").

Its components are Rust, so an app that uses it builds with Rust, and its web build compiles the library into the
app's `nsh.wasm`: that needs the `wasm32-unknown-unknown` target, and a `clang` and `llvm-ar` that compile to
WebAssembly (NSH's web docs, "Apps with Rust components"). A host whose web side loads only an app's JavaScript
cannot run such an app on the web.

## NSH versions

Each NSH release line has a minor line of this library's releases of its own: NSH 0.11 has `0.2.x`, NSH 0.10
`0.1.x`, and the next NSH line starts `0.3.0`. Each release is on crates.io and tagged `v<version>` (`v0.2.0`) in this
repository. To take another than the newest:

- the newest of a release line: a requirement, `nsh add nsh-ui@0.2` (`nsh.json` keeps `"0.2"`); a given
  release: `nsh add nsh-ui@0.2.0`;
- from this repository instead of crates.io: `nsh add github:native-shell/nsh-ui`, which takes the newest release
  tag (NSH counts a tag whose name is a version, with or without the `v`), lists it with its tag and requirement
  (`{ "github": "native-shell/nsh-ui", "tag": "v0.2.0", "version": "^0.2.0" }`) and pins the tag's commit in
  `nsh.lock`; `--tag v0.2.0` takes a given release;
- the default branch, ahead of the newest release: `nsh add github:native-shell/nsh-ui --rev main`, which
  `nsh.json` keeps as the rev; `nsh.lock` pins the commit it resolved to;
- a commit: `--rev <commit>`.

The default branch follows NSH's latest release. Under an older NSH, a release made for a newer one is refused
(`nsh-core requires nsh 0.11; this is nsh 0.10.1`): add its row below instead. An older line's row adds the library's
line with its requirement (`nsh add nsh-ui@0.1`), so that `nsh update` still takes its patch releases.

| NSH | This library | Add it with |
|---|---|---|
| 0.11 | `0.2.0` and its later `0.2.x` releases | `nsh add nsh-ui` |
| 0.10 | `0.1.0` and its later `0.1.x` releases | `nsh add nsh-ui@0.1` |
| 0.9.0 | `3111807`, the last commit for 0.9 (no release), under the former name `nsh-longbridge` | `nsh add github:native-shell/nsh-ui --rev 311180756a0d971617620b5c64c86b2e53e7554e` |

The library was named `nsh-longbridge` until `0.2.0`: `0.1.0` and every commit before the rename, the 0.9.0 row's
included, are imported as `nsh-longbridge` (`nsh_longbridge` in Rust), also `0.1.0` of the `nsh-ui` crate.
[docs/api-design.md](docs/api-design.md) "Exceptions" has the migration.

A Rust app requires the same line (`nsh-ui = "0.2"`, or `"0.1"` for NSH 0.10), or for a commit, takes it from
this repository (`nsh-ui = { git = "https://github.com/native-shell/nsh-ui", rev = "…" }`), and requires
nsh's crates of its NSH's release line (`nsh-core = "0.11"`, `"0.10"`, or `"0.9"` for 0.9.0).

On NSH 0.9.0, a theme file that copies this library's entries loses those written with `min()`, `max()` or `clamp()`
or naming a `font-weight-*` (`radius-xs`, `scale-active-sm`, `kbd-tooltip-radius`, `label-font-weight` and the ones
derived from them): `nsh build` warns `is no number, ignored` for those and builds, and reads `font-weight-medium`
and `font-weight-semibold` themselves as font families, silently. NSH 0.10.0 reads them all.

## Agent skill

Coding agents building an app with this library get its skill, which works alongside NSH's own: which component to
use, how to compose, theme and test them.

```sh
npx skills add native-shell/nsh-ui
```

It installs into the project's `.agents/skills/` (and `.claude/skills/` for Claude Code); add `-g` to install it for
every project in your home folder instead. [The Agent skill page](https://ui.nsh.dev/skill)
has the rest: where each file goes and what the skill covers.

An MCP server serves the same references on demand, and does what a skill cannot: it checks code against the specs,
adds the library to an app and makes theme files. Add it to the app's `.mcp.json` (Node 18 or later; no clone), pinned
to the release the app uses (`#v0.2.0`), or the commit:

```json
{
  "mcpServers": {
    "nsh-ui": { "command": "npx", "args": ["-y", "github:native-shell/nsh-ui#v0.2.0"] }
  }
}
```

| Tool | Does |
|---|---|
| `list_components`, `search_components` | Every component, or those for what the UI needs, with what to use instead |
| `get_component` | A component's reference (props, events, parts, examples); with `full`, its whole spec |
| `get_tokens`, `get_rules` | A component's tokens, a preset theme file or how theming works; the skill's rules |
| `check_usage` | Reads TSX, Rust or a theme file and reports, by line, every component, prop, event, value and token name the specs do not define, with the closest one they do |
| `add_to_project` | The edits that make an app depend on the library at the served release, from crates.io, or else at the served commit (`nsh.json` for TSX, `Cargo.toml` for Rust); `apply` writes them |
| `create_theme` | A theme file from a few tokens (seeds, colors, type, component tokens), checked against their names and kinds |

When the app's `Cargo.lock` or `nsh.lock` pins another commit than the docs served, every result says so, with the
`npx` line that serves the matching docs. For agents that read the web,
[llms.txt](https://ui.nsh.dev/llms.txt) indexes the references and
[llms-full.txt](https://ui.nsh.dev/llms-full.txt), made when the site is built, holds them in
one file.

## Platforms

The web and the desktops first: reviewed on macOS, built and spot-checked on Windows and Linux. Sizes have pointer and
touch values throughout; phones are reviewed later.

An iOS or Android app that embeds NSH needs the library compiled into its runtime, which the SDK NSH builds does not
have: [embed/](embed/README.md) names the UI sets, and NSH's own build makes the SDK (`NativeShell.xcframework`,
`nsh.aar`) with them. It loads and draws the components in the simulators; that is a build, not the review of how they
look and feel on a phone.

## Customize

Every look is a token. Seed tokens (`radius`, `spacing`, `control-height`, `text-control`, `duration`) reshape
every component in proportion, semantic tokens (`primary`, `border`) restyle a role, and component tokens
(`button-radius`) one kind of component. `ThemeScope` themes part of a screen (`provide_theme_scope` does it without a
view, for Rust components that wrap these); `class` and `style` reach a single instance. A token left unset derives from
the tier below, so hover, press and focus states follow a changed color.

The default look is neutral. The library's other styles are items of a registry in shadcn's format: styles (`nsh`, the
look of nsh.dev, and `compact`) and color themes (`longbridge`, `violet`, `blue`), which go together in any pairing. An
item is a theme file, so an app takes one by saving it:

```sh
curl -o theme.json https://ui.nsh.dev/r/nsh.json
```

and names it in `nsh.json` (`"theme": "theme.json"`). [docs/tokens.md](docs/tokens.md) "Style registry" says how items
are combined, and how to add one or serve your own. `themes/default.json` has every token at its default.

## Documentation

- [Components](docs/components/README.md): find one by what it is for; each has a spec
- [Tokens](docs/tokens.md): the tiers, the names and how values derive
- [Conventions](docs/conventions.md): how a component is built and drawn
- [API design](docs/api-design.md): the rules of the public API, and what is breaking
- [Why Rust](docs/language.md): why the library is Rust and not TSX, what it costs, and when to revisit
- `gallery/`: an app showing every component in light and dark, with its tokens editable live

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md): what the library accepts, how its API is designed, and how a pull request is
written.

## License

Copyright 2026 Longbridge. Licensed under the [Apache License, Version 2.0](LICENSE).

## Acknowledgments

The default look and the theme variables' names draw on [shadcn/ui](https://ui.shadcn.com) (MIT), so its themes can be
used as theme files here.
