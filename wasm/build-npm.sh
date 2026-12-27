#!/usr/bin/env bash
# Builds the wasm32-unknown-unknown module of wasm/Cargo.toml and fills wasm/js/ for `npm pack`:
# steam.wasm (the name that load() with no argument reads), LICENSE-MIT, LICENSE-APACHE, NOTICE.
# The copied files are git-ignored. Extra arguments go to cargo build, for example --offline --locked.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml" "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_steam_wasm.wasm" "$root/wasm/js/steam.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$root/$f" "$root/wasm/js/$f"; done
echo "build-npm: wasm/js/ holds steam.wasm, LICENSE-MIT, LICENSE-APACHE and NOTICE"
