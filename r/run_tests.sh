#!/usr/bin/env bash
# Builds the R package against the C library of capi/ and runs its testthat tests.
# Run from the repository root after: cargo build --release -p ricemath-graph-invariants-capi
set -euo pipefail
export PATH="$HOME/.local/rlang/bin:$PATH"
root="$PWD"
lib="$root/target/r-lib"
rm -rf "$lib"
mkdir -p "$lib"
export RICEMATH_CAPI_INCLUDE="$root/capi/include"
export RICEMATH_CAPI_LIB="$root/target/release/libricemath_graph_invariants_capi.a"
test -f "$RICEMATH_CAPI_LIB"
# Build in a copy so that no object file is left in the source folder.
work="$root/target/r-src"
rm -rf "$work"
mkdir -p "$work"
cp -R r "$work/graphinv"
R CMD INSTALL --no-test-load --library="$lib" "$work/graphinv"
export R_LIBS="$lib"
export RICEMATH_FIXTURES="$root/tests/fixtures"
(cd r/tests && Rscript -e 'library(testthat); library(graphinv); res <- test_dir("testthat", reporter = "summary", stop_on_failure = TRUE, package = "graphinv", load_package = "installed")')
