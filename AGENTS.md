# Working on nsh-longbridge

A component library for NSH apps: this library's look on `nsh/base`'s behavior, one Rust implementation for TSX and
Rust apps. These notes are for contributors and coding agents alike.

## Read first

- [README.md](README.md): what the library is and promises.
- [docs/conventions.md](docs/conventions.md): how a component is built and drawn.
- [docs/api-design.md](docs/api-design.md): the rules of the public API. **Read it, and `docs/conventions.md`,
  before adding or changing any public API**: a component, a prop, an event or its payload, a ref method, a part's
  class or style, a slot, a type exported from `src/lib.rs`, a token.
- [docs/tokens.md](docs/tokens.md): tokens, their tiers and names.
- `docs/components/<name>.md`: each component's spec; [docs/components/README.md](docs/components/README.md) indexes
  them.

## Changing the public API

1. **Spec first.** Change the component's spec (its API tables, and for a new component its comparison with
   `nsh/base`'s counterpart) before the code, in the same pull request or one before it.
2. **Follow `docs/api-design.md`.** Take `nsh/base`'s name for the same thing; otherwise NSH's naming rules as that
   document restates them. Within `0.1.x` the API only grows: its "Versions" section lists what counts as breaking.
   Never rename or remove a released name to satisfy a rule; a breaking change is a maintainer's decision.
3. **Run `cargo test --test api`.** It checks names, payloads, controlled pairs, parts, shared types, Rust exports,
   token names, and that every prop, event and method is documented and in its spec. Do not add an exception to
   its lists without saying so in the pull request.
4. **List the API changes in the pull request description**: every added or changed prop, event, method, part,
   slot, type and token, each with the rule ids of `docs/api-design.md` it was checked against, and whether it is
   breaking.

## Checks

- `cargo check`, `cargo fmt --check`
- `cargo test --test api`, `cargo test --test tokens`, `cargo test --test skill`, and the tests of the components a
  change touches (`cargo test --test <component>`). `NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens` regenerates the
  token tables and `themes/default.json`.
- The agent skill's references (`skills/nsh-longbridge/references/`) are generated from the specs, the component
  index and `docs/tokens.md`: a change to them is followed by `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`.
  `skills/nsh-longbridge/SKILL.md` is written by hand; update it when a rule it states changes. The same test
  regenerates `website/public/llms.txt` and `llms-full.txt` from them.
- The MCP server (`mcp/server.mjs`, run by `npx` through `package.json`) serves those files as they are:
  `cargo test --test mcp` runs it with Node and checks every component, token table, preset and the rules.

## Writing

- English everywhere: code, doc comments, docs, commit messages, pull requests.
- Commit titles are `<area>: <Sentence>` (`button: Add …`, `docs: …`), with code names in backticks.
- This repository is public: no product, customer or internal project names, internal links or business context in
  code, docs, commits or pull requests.
