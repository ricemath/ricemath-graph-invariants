#!/usr/bin/env bash
# The pyo3 step of tools/gate.sh: build python/pyo3 offline, clippy -D warnings, scan for the
# unsafe keyword, then run the pyo3 tests under pytest. Run from anywhere.
# `check.sh --lock` first writes python/pyo3/Cargo.lock from the local cargo cache.
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export CARGO_NET_OFFLINE=true
cd "$(dirname "$0")/../.."
manifest=python/pyo3/Cargo.toml
export CARGO_TARGET_DIR="$PWD/target/pyo3"
if [ "${1:-}" = "--lock" ] || [ ! -f python/pyo3/Cargo.lock ]; then
  cargo generate-lockfile --offline --manifest-path "$manifest"
fi
if grep -rnw unsafe python/pyo3/src; then
  echo "python/pyo3/src must not use unsafe"
  exit 1
fi
cargo metadata --offline --locked --format-version 1 --no-deps > target/pyo3-root-metadata.json
cargo build --offline --locked -j 2 --manifest-path "$manifest"
cargo clippy --offline --locked -j 2 --manifest-path "$manifest" --all-targets -- -D warnings
cargo fmt --manifest-path "$manifest" --check
module_dir="$CARGO_TARGET_DIR/module/pyrmathgraphinvariants"
mkdir -p "$module_dir"
cp "$CARGO_TARGET_DIR/debug/lib_native_pyo3.so" "$module_dir/_native_pyo3.abi3.so"
env -u CARGO_TARGET_DIR cargo build --offline --locked -j 2 --release -p ricemath-graph-invariants-capi
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/libricemath_graph_invariants_capi.so" \
  RICEMATH_GRAPH_INVARIANTS_PYO3="$module_dir/_native_pyo3.abi3.so" \
  RICEMATH_ROOT_METADATA="$PWD/target/pyo3-root-metadata.json" \
  python3 -m pytest -q -p no:cacheprovider python/pyo3/tests
