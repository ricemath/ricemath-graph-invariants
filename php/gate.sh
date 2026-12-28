#!/usr/bin/env bash
# PHP package checks, run from anywhere. A missing php is the only reason to skip.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }
python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-graph-invariants-capi
case "$(uname -s)" in
  Darwin) lib=libricemath_graph_invariants_capi.dylib ;;
  MINGW*|MSYS*) lib=ricemath_graph_invariants_capi.dll ;;
  *) lib=libricemath_graph_invariants_capi.so ;;
esac
RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/$lib"
[ -f "$RICEMATH_GRAPH_INVARIANTS_LIB" ] || { echo "PHP: $RICEMATH_GRAPH_INVARIANTS_LIB was not built" >&2; exit 1; }
export RICEMATH_GRAPH_INVARIANTS_LIB
mkdir -p target/php
# The replay reads the data files of tests/ that the Java step also reads; no step writes them.
while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -print0)
for test in coverage errors loader replay page; do
  echo "PHP test: $test"
  php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$test.php"
done
echo "PHP: all tests and the example of the page passed"
