#!/bin/sh
# Builds the embedding SDK with this library linked in, by NSH's own xtask in
# a checkout of NSH at the commit Cargo.toml names.
#
# Usage: NSH_CHECKOUT=<checkout> scripts/build.sh ios|android [options]
#   The options are those of `cargo xtask ios-embed` and `android-embed`
#   (`--no-catalyst`, `--no-dev`, `--abi arm64-v8a`, ...): `--help` lists them.
# The last line printed is the directory the SDK is in.
set -eu

embed=$(cd "$(dirname "$0")/.." && pwd)
rev=$(sed -n 's/^nsh-base = .*rev = "\([0-9a-f]*\)".*/\1/p' "$embed/Cargo.toml" | head -1)

case "${1:-}" in
  ios | android) task=$1-embed ;;
  *) echo "usage: NSH_CHECKOUT=<checkout> $0 ios|android [options of the xtask]" >&2; exit 2 ;;
esac
shift

# The xtask packs its checkout's Swift and Java sources with this crate, and
# refuses a checkout of another commit; said here with what to do about it.
if [ "$(git -C "${NSH_CHECKOUT:-/dev/null}" rev-parse HEAD 2>/dev/null)" != "$rev" ]; then
  echo "NSH_CHECKOUT must name a checkout of NSH at $rev:" >&2
  echo "  git clone https://github.com/longbridge/nsh && git -C nsh checkout $rev" >&2
  exit 1
fi

cd "$NSH_CHECKOUT"
exec cargo xtask "$task" --runtime "$embed" "$@"
