#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for `npm pack`.
# Extra arguments go to cargo (for example --offline --locked). The copied files are git-ignored.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cargo build "$@" --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm" \
  "$root/wasm/js/ricemath_graph_invariants_wasm.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$root/$f" "$root/wasm/js/$f"; done
echo "wasm/js staged: ricemath_graph_invariants_wasm.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
