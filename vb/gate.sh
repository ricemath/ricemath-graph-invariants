#!/usr/bin/env bash
# Visual Basic gate: build over the C# assembly, run the tests, run the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cargo build --release --offline --locked -p ricemath-graph-invariants-capi
lib="$PWD/target/release/libricemath_graph_invariants_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: $lib was not built" >&2; exit 1; }
# The replay data are the files of tests/fixtures that the C# tests read; no earlier step is needed.
rm -rf target/vb
mkdir -p target/vb/nosrc
for proj in vb/tests/RiceMath.GraphInvariants.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/target/vb/nosrc" >/dev/null
  dotnet build "$proj" -c Release --no-restore -warnaserror >/dev/null
done
export RICEMATH_GRAPH_INVARIANTS_LIB="$lib"
dotnet target/vb/RiceMath.GraphInvariants.Vb.Tests/bin/Release/net10.0/RiceMath.GraphInvariants.Vb.Tests.dll
# The example and its output come from the page.
python3 -I - vb/README.md target/vb/page <<'PY'
import re, sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
m = re.search(r"```vb\n(.*?)```\n\s*The program prints:\s*```text\n(.*?)```", text, re.S)
if not m:
    sys.exit("Visual Basic: the page has no example with its output")
out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
(out / "Program.vb").write_text(m.group(1))
(out / "expected.txt").write_text(m.group(2))
PY
cmp target/vb/page/Program.vb vb/example/Program.vb || { echo "Visual Basic: the example of the page differs from vb/example/Program.vb" >&2; exit 1; }
dotnet target/vb/Example/bin/Release/net10.0/Example.dll > target/vb/page/actual.txt
cmp target/vb/page/expected.txt target/vb/page/actual.txt || { echo "Visual Basic: the output of the example differs from the page" >&2; exit 1; }
echo "Visual Basic: tests, coverage of page names, errors and page example passed"
