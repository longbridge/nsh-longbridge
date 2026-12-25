# Contributing Guide

Contributions are welcome. If you find a bug or have an idea, please open an issue or submit a pull request.

Please submit **one PR that does one thing**. It makes your change easier to review and faster to merge.

This repository is managed the way [NSH](https://github.com/longbridge/nsh/blob/main/CONTRIBUTING.md) is; this guide
is what of it applies to a component library. Before writing code, read [AGENTS.md](AGENTS.md) (the project rules,
commands and conventions) and the documents it names for the area you change.

## Scope: what this library accepts

This is NSH's official UI library: styled components on `nsh/base`'s behavior, for TSX and Rust apps, restyled
through design tokens. Every app that installs it builds and ships it, so every component, prop and dependency costs
all of them.

### Where a change belongs

| The change | Its place |
|---|---|
| Behavior: state, keys, focus, accessibility, positioning; anything a component with another look needs too | `nsh/base`, in [NSH](https://github.com/longbridge/nsh). The component's spec notes it under "NSH gaps"; it is not worked around here |
| The look of a component: its parts, sizes, variants and states | This library, drawn from tokens |
| A style: colors, radii, density, a brand | A theme file. The library's own are items of the [style registry](docs/tokens.md#style-registry), in `registry/` |
| A composition for one app's screens, a domain component | The app |
| Something useful to some apps that is not a common component | An [nshm](https://nsh.dev) of its own |

### Styles are tokens

The library offers many styles and prefers none. A component never knows which style it is drawn in:

- No color, radius or size of a brand is written in a component, and no variant or prop exists for one brand. Where a
  style needs something no token reaches, the change is a token whose default keeps the look as it is.
- The default look is neutral. A brand's style is an optional item of the registry that an app
  chooses.
- A new item must read well in light and dark, on every component of the gallery. Open an issue first.

### What we take

In order of preference, and without a prior issue:

- **Bug fixes**, on any platform.
- **Performance**: less work to build, lay out and draw a component.
- **Refinements**: smoother motion, better focus and accessibility, details that make a state read clearly.
- **Completing existing components**: an option or part that comparable libraries generally offer. One shaped by a
  single app's workflow belongs in the app.

A **new component**, or a feature the library has in no form, needs an issue and a maintainer's agreement first. It is
accepted when all of these hold:

- Apps cannot get it by composing the components there are, or with `class`, `style`, slots and tokens.
- Many apps need it, not one app's scenario.
- It works on every platform NSH supports, or says how the others behave.
- Its cost is justified: dependencies, binary size and build time.

"Library X has it" is not a reason by itself. A pull request that adds a feature without that agreement may be closed
without a review of its code, however well it is written.

### What we do not accept

- A second component for a role one already has, or an alias for a name from another library.
- Compatibility layers for React, React Native or a web component library.
- Features outside the UI: networking, storage, accounts, analytics.
- A third-party framework or SDK as a dependency.

Reviewers, people and AI agents alike, judge scope first: a pull request that adds public API or a dependency is
checked against this section before its implementation is reviewed.

## API design

[docs/api-design.md](docs/api-design.md) holds the rules, and `cargo test --test api` checks many of them. Three
matter before any code is written:

- **The shape comes first.** Could existing API do it? Does it extend what exists (a field on an event before a new
  event)? Does it add at most one new name, and solve the problem the way its sibling components do?
- **`nsh/base`'s name for the same thing.** Otherwise a short, neutral word for what it means, not for how it works
  today.
- **Every new public item must justify itself**: the real use case, and why existing API, a token or the app cannot
  solve it. Do not change public API as a side effect of a fix; propose it on its own.

Released API is not broken within a minor line. "Versions" and "Exceptions" in that document say what counts as
breaking and how a maintainer's exception is recorded.

## AI-assisted contributions

We welcome contributions written with AI, including pull requests where all of the code was generated. What matters is
whether the change is thoughtful, focused and well validated, and the contributor is always responsible for the
result. Before opening a pull request, make sure that:

- The problem is real, the change is necessary, and a new feature is within the [scope](#scope-what-this-library-accepts).
- The API and implementation follow the existing patterns and the rules in [AGENTS.md](AGENTS.md).
- You have reviewed the code and tested it, and a visible change has been looked at in the gallery.
- The diff is as small as practical. A refactor the root cause needs is part of the change; unrelated cleanup and
  formatting are not. Do not substitute retries, swallowed errors or guards for understanding the fault.

## Commits and pull requests

Commit subjects and pull request titles name the area first, then say what changed as an imperative sentence:

```
<area>: <What the change does>
```

- The area is the component's module name (`button`, `dropdown_menu`), `components` for a new one, or one of `theme`,
  `registry`, `gallery`, `mcp`, `website`, `skills`, `embed`, `docs`, `deps`, `ci`. Name one area only, never several
  separated by commas: when a change spans several, name the part it is mostly about.
- The sentence starts with a capital letter, has no trailing period and fits in about 72 characters with its area.
  Code names are in backticks. It says what the change does for a user of the library, not which files moved:
  ``dialog: Keep a bottom sheet as tall with a grabber as without it``, not `dialog: Update dialog.rs`.
- Do not use conventional prefixes (`fix:`, `feat:`, `chore:`). Pull requests are squash merged and GitHub appends
  their number.
- The body, optional for small changes, explains why: the problem, the approach and what it costs.

The pull request's description follows the [template](.github/pull_request_template.md):

- **Public API**: every added, changed or removed prop, event, method, part, slot, type and token, with one line on
  what it is for and why it is needed. A reviewer should be able to judge the API without reading the diff.
- **Breaking Changes**: a `diff` of the old and the new usage.
- **Screenshots**: required for every visible change, before and after, on the web and macOS, light and dark, in the
  states it affects.

## Development and testing

The library needs Rust through rustup, and Node for the MCP server's tests. The gallery needs the
[`nsh` CLI](https://nsh.dev) of the release AGENTS.md "NSH" names; its web build also needs the
`wasm32-unknown-unknown` target and LLVM's `clang` and `llvm-ar`. The website needs [Bun](https://bun.sh).

Run these before opening a pull request ([AGENTS.md](AGENTS.md) "Checks" has the rest, and what to regenerate):

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

For a change to a component's look or behavior, look at its page in the gallery, in light and dark, and run the
gallery's tests:

```sh
cd gallery
nsh run
nsh test --target web
```

When reviewing such a change, check that the tests and the description cover the behavior it claims, with its states
and edge cases. Ask for a manual check only for what automated tests cannot exercise, and name the scenario and the
platform: input methods, screen readers and gestures are typical.
