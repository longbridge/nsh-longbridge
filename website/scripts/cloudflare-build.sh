#!/bin/sh
# The build command of the site's Cloudflare Pages project, which builds each
# push to `main` itself (output directory `website/site`). Its image has
# Node, Bun and Python but no Rust, and gives no root for a package manager,
# so what the gallery's web build needs goes to the home folder first: Rust
# for wasm32, the `nsh` CLI of the release `Cargo.lock` resolves, clang and
# llvm-ar for wasm32 (wasi-sdk's), and libclang for bindgen, of the same LLVM.
# A build has 20 minutes, and starts without a Cargo cache.
set -eu

repo=$(cd "$(dirname "$0")/../.." && pwd)
tools="$HOME/nsh-ui-build"
mkdir -p "$tools"

nsh=$(awk '/^name = / { name = $3 } /^version = / && name == "\"nsh-core\"" { gsub(/"/, "", $3); print $3 }' "$repo/Cargo.lock")
if ! printf '%s' "$nsh" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "Cargo.lock does not have one nsh-core: '$nsh'" >&2
  exit 1
fi
# A `[patch.crates-io]` needs the CLI of its commit, built from source (as
# `.github/workflows/website.yml` does), which this build has no time for.
if ! grep -A2 '^name = "nsh-core"$' "$repo/Cargo.lock" | grep -q '^source = "registry+'; then
  echo "Cargo.lock's nsh-core is not a crates.io release" >&2
  exit 1
fi

echo "› Rust"
curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown
. "$HOME/.cargo/env"

echo "› nsh $nsh"
curl -fsSL https://nsh.dev/install.sh | NSH_VERSION="v$nsh" sh
export PATH="$HOME/.local/bin:$PATH"
nsh --version

echo "› clang for wasm32"
sdk=wasi-sdk-24.0-x86_64-linux
curl -fsSL -o "$tools/sdk.tar.gz" "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-24/$sdk.tar.gz"
echo "c6c38aab56e5de88adf6c1ebc9c3ae8da72f88ec2b656fb024eda8d4167a0bc5  $tools/sdk.tar.gz" | sha256sum -c -
tar -xzf "$tools/sdk.tar.gz" -C "$tools"
export CC_wasm32_unknown_unknown="$tools/$sdk/bin/clang"
export AR_wasm32_unknown_unknown="$tools/$sdk/bin/llvm-ar"

pip install --quiet --target "$tools/libclang" libclang==18.1.1
export LIBCLANG_PATH="$tools/libclang/clang/native"
# The wheel is the library alone: clang's own headers are the SDK's.
export BINDGEN_EXTRA_CLANG_ARGS="-isystem $(echo "$tools/$sdk"/lib/clang/*/include)"

# As in the gallery's test workflow: nsh keeps the lockfile it finds in the
# workspaces it generates. Without one, Cargo may take a newer `nsh-core` for
# the icon nshms than the library's, and the app would link two of them.
for workspace in rust rust-describe; do
  mkdir -p "$repo/gallery/.nsh/$workspace"
  cp "$repo/Cargo.lock" "$repo/gallery/.nsh/$workspace/Cargo.lock"
done

# nsh links the web runtime with fat LTO over one codegen unit, which takes 7
# to 14 minutes here by the machine a build gets, too near the 20 it has.
# These keep it well under, for a somewhat larger `nsh.wasm`.
export CARGO_PROFILE_WEB_LTO=thin
export CARGO_PROFILE_WEB_CODEGEN_UNITS=16

echo "› site"
(cd "$repo/website" && bun install --frozen-lockfile)
sh "$repo/website/scripts/build-site.sh"
