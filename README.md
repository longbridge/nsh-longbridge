# nsh-longbridge

A component library for [NSH](https://github.com/longbridge/nsh) apps: a neutral look on `nsh/base`'s behavior, one
Rust implementation for TSX and Rust apps, customizable through design tokens.

See every component, and make a theme, in the [gallery](https://longbridge.github.io/nsh-longbridge/).

## Install

```sh
nsh add github:longbridge/nsh-longbridge
```

```tsx
import { Button } from "nsh-longbridge";

<Button variant="outline">Save</Button>;
```

Rust apps depend on the crate (`nsh-longbridge = { git = "https://github.com/longbridge/nsh-longbridge" }`) and
`use nsh_longbridge::*`.

It requires NSH 0.9. Within `0.1.x` the public API only grows, but for one recorded change: press events carry a
`PressEvent` (see [CHANGELOG.md](CHANGELOG.md) for the migration).

## Agent skill

Coding agents building an app with this library get its skill, which works alongside NSH's own: which component to
use, how to compose, theme and test them.

```sh
npx skills add longbridge/nsh-longbridge
```

It installs into the project's `.agents/skills/` (and `.claude/skills/` for Claude Code); add `-g` to install it for
every project in your home folder instead. [The Agent skill page](https://longbridge.github.io/nsh-longbridge/skill)
has the rest: where each file goes and what the skill covers.

The same references are served on demand by an MCP server, for agents that take tools rather than skills. Add it to the
app's `.mcp.json` (Node 18 or later; no clone):

```json
{
  "mcpServers": {
    "nsh-longbridge": { "command": "npx", "args": ["-y", "github:longbridge/nsh-longbridge"] }
  }
}
```

Its tools: `list_components`, `search_components` (by what the UI is for), `get_component` (a reference, or with
`full` the whole spec), `get_tokens` (a component's tokens, a preset theme file, or how theming works) and `get_rules`
(the skill's rules). Pin `#<commit>` after the repository to match the version the app uses. For agents that read the
web, [llms.txt](https://longbridge.github.io/nsh-longbridge/llms.txt) indexes the references and
[llms-full.txt](https://longbridge.github.io/nsh-longbridge/llms-full.txt) holds them in one file.

## Platforms

The web and the desktops first: reviewed on macOS, built and spot-checked on Windows and Linux. Sizes have pointer and
touch values throughout; phones are reviewed later.

## Customize

Every look is a token. Seed tokens (`radius`, `spacing`, `control-height`, `text-control`, `duration`) reshape
every component in proportion, semantic tokens (`primary`, `border`) restyle a role, and component tokens
(`button-radius`) one kind of component. `ThemeScope` themes part of a screen (`provide_theme_scope` does it without a
view, for Rust components that wrap these); `class` and `style` reach a single instance. A token left unset derives from
the tier below, so hover, press and focus states follow a changed color. Theme files are in `themes/`.

## Documentation

- [Components](docs/components/README.md): find one by what it is for; each has a spec
- [Tokens](docs/tokens.md): the tiers, the names and how values derive
- [Conventions](docs/conventions.md): how a component is built and drawn
- [API design](docs/api-design.md): the rules of the public API, and what is breaking
- [Why Rust](docs/language.md): why the library is Rust and not TSX, what it costs, and when to revisit
- `gallery/`: an app showing every component in light and dark, with its tokens editable live

## License

Copyright 2026 Longbridge. Licensed under the [Apache License, Version 2.0](LICENSE).

## Acknowledgments

The default look and the theme variables' names draw on [shadcn/ui](https://ui.shadcn.com) (MIT), so its themes can be
used as theme files here.
