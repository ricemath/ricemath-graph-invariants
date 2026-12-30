#!/usr/bin/env bash
# Swift package gate: generator check, build with warnings as errors, tests, page example.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-graph-invariants-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_graph_invariants_capi.so" ] || { echo "Swift: the C library was not built" >&2; exit 1; }
mkdir -p target/swift
# The tests read tests/fixtures and tests/data directly, as the Java step does; no file is written.
flags=(--package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")
swift build "${flags[@]}"
swift test "${flags[@]}" 2>&1 | tee target/swift/test.log
executed="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\?, with \([0-9][0-9]*\) failures\?.*/\1 \2/p' target/swift/test.log | tail -n 1)"
[ -n "$executed" ] || { echo "Swift: no XCTest summary line in the output" >&2; exit 1; }
set -- $executed
[ "$1" -gt 0 ] || { echo "Swift: no test was executed" >&2; exit 1; }
[ "$2" -eq 0 ] || { echo "Swift: $2 test failures" >&2; exit 1; }
if grep -q "skipped" target/swift/test.log; then echo "Swift: a test was skipped" >&2; exit 1; fi
# The example of the page must be the example program and must print the text of the page.
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("swift/README.md").read_text()
found = re.search(r"```swift\n(import RiceMathGraphInvariants\n.*?)```\s*```text\n(.*?)```", page, re.S)
assert found, "Swift: the page has no complete example with output"
program = Path("swift/Sources/RiceMathGraphInvariantsExample/main.swift").read_text()
assert program == found.group(1), "Swift: the example program differs from the page"
Path("target/swift/page-output.txt").write_text(found.group(2))
PY
swift run "${flags[@]}" RiceMathGraphInvariantsExample > target/swift/example-output.txt
cmp target/swift/example-output.txt target/swift/page-output.txt || { echo "Swift: the example output differs from the page" >&2; exit 1; }
echo "Swift: generator check, tests and page example passed"
