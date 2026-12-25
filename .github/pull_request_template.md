Closes #[issue number]

## Description

Describe in English the changes made in this pull request and the problem it solves.
Please keep **1 PR to solve 1 problem**, and keep **small improvements small** to make the PR easier to review and to merge.

## Screenshots

For a visible change, in the states it affects. If none, remove this section.

|             | Before                       | After                       |
| ----------- | ---------------------------- | --------------------------- |
| Web, light  | [Put Before Screenshot here] | [Put After Screenshot here] |
| Web, dark   | [Put Before Screenshot here] | [Put After Screenshot here] |
| macOS, light | [Put Before Screenshot here] | [Put After Screenshot here] |
| macOS, dark | [Put Before Screenshot here] | [Put After Screenshot here] |

## Public API

List every prop, event, method, part, slot, type and token this pull request adds, changes or removes, grouped by component, with the rule ids of [docs/api-design.md](../docs/api-design.md) it was checked against. If none, remove this section.

- `Button`: prop `example?: boolean` — what it does, and why existing API, a token or the app cannot do it.

## Breaking Changes

Describe any breaking changes, which are a maintainer's decision. If none, remove this section.

```diff
- Old code snippet
+ New code snippet
```

## How to Test

Describe the tests you ran to verify your changes, so we can reproduce them.

## Checklist

- [ ] I have read the [CONTRIBUTING](../CONTRIBUTING.md) document and followed the guidelines.
- [ ] Reviewed the changes in this PR and confirmed AI generated code (if any) is accurate.
- [ ] Passed `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo test --locked`.
- [ ] Looked at the related gallery pages in light and dark (if the change is visible).
