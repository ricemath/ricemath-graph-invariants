#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case "
$installed
" in
    *"
$1
"*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
python3 -c 'import setuptools, wheel' 2>/dev/null || fail "required Python modules setuptools and wheel are not installed"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
require_tool eslint
require_tool prettier
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is not installed"
done

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
shopt -s nullglob
for workflow in .github/workflows/*.yml; do
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$ ]] || fail "$workflow: action must be pinned by full commit hash with a tag: $line"
    fi
  done < "$workflow"
done
shopt -u nullglob

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


fields = {}
for line in Path("CITATION.cff").read_text(encoding="utf-8").splitlines():
    match = re.fullmatch(
        r'\s*(?:-\s+)?(cff-version|title|license|orcid|doi|date-released):[ \t]*(.*)', line
    )
    if match:
        key, value = match.groups()
        value = value.strip()
        if key in {"orcid", "doi", "date-released"}:
            require(value in {'""', "''"}, f"CITATION.cff {key} must be empty")
        else:
            require(key not in fields, f"duplicate CITATION.cff {key}")
            fields[key] = value.strip('"\'')

require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
require(bool(fields.get("title")), "CITATION.cff title is required")
require(fields.get("license") == "MIT OR Apache-2.0", "CITATION.cff license mismatch")
metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(metadata.get("title") == fields["title"], ".zenodo.json title mismatch")
require(metadata.get("license") == "MIT OR Apache-2.0", ".zenodo.json license mismatch")
for key in ("doi", "publication_date"):
    require(metadata.get(key) == "", f".zenodo.json {key} must be empty")
creators = metadata.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators are required")
for creator in creators:
    require(creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-graph-invariants-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-graph-invariants-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_graph_invariants_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_graph_invariants_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same words as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-graph-invariants-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm target/wasm/ricemath_graph_invariants_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_graph_invariants_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_graph_invariants_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/replay_oracle.mjs target/wasm/ricemath_graph_invariants_wasm.wasm
node wasm/tests/kinds.mjs target/wasm/ricemath_graph_invariants_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_graph_invariants_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; marked = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "WebAssembly: binding census, an example for each wrapper member that no other example calls"
# census-wasm-begin (tests/sverif.rs example_census reads this block)
node --input-type=module -e '
import { readFileSync } from "node:fs";
const { load, KIND, GraphError } = await import(process.cwd() + "/wasm/js/graph-invariants.js");
const m = await load(readFileSync(process.argv[1]));
const g = m.graphs;
const check = (ok, what) => { if (!ok) throw new Error("census: " + what); };
const p = g.path(5);
check(p.n === 5 && m.diameter(p) === 4 && m.spanningTreeCount(p) === 1n, "path");
const c = g.cycle(5);
check(c.n === 5 && m.girth(c) === 5 && m.spanningTreeCount(c) === 5n, "cycle");
const k = g.complete(5);
check(k.n === 5 && m.triangleCount(k) === 10n && m.spanningTreeCount(k) === 125n, "complete");
const s = g.star(5);
check(m.diameter(s) === 2 && m.triangleCount(s) === 0n && m.spanningTreeCount(s) === 1n, "star");
const w = g.wheel(6);
check(m.radius(w) === 1 && m.girth(w) === 3 && m.componentCount(w) === 1, "wheel");
const q = g.hypercube(3);
check(q.n === 8 && m.girth(q) === 4 && m.diameter(q) === 3, "hypercube");
const b = g.completeBipartite(2, 3);
check(b.n === 5 && m.girth(b) === 4 && m.spanningTreeCount(b) === 12n, "completeBipartite");
const even = g.cycle(6);
const lap = Array.from(m.laplacianSpectrum(even)).sort((x, y) => x - y);
const signless = Array.from(m.signlessLaplacianSpectrum(even)).sort((x, y) => x - y);
check(lap.every((x, i) => Math.abs(x - signless[i]) < 1e-9), "signlessLaplacianSpectrum");
const norm = m.normalizedLaplacianSpectrum(c).reduce((x, y) => x + y, 0);
check(Math.abs(norm - c.n) < 1e-9, "normalizedLaplacianSpectrum");
let kind = KIND.OK;
try { g.path(m.graphs.complete(32).n + 1); } catch (e) { kind = e instanceof GraphError ? e.kind : -1; }
check(kind === KIND.INVALID_INPUT, "KIND");
console.log("binding census: wasm members ran");
' target/wasm/ricemath_graph_invariants_wasm.wasm
# census-wasm-end

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/libricemath_graph_invariants_capi.so" RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: wheel build, install and replay"
wheel_dir=target/wheels
mkdir -p "$wheel_dir"
find "$wheel_dir" -name 'pyrmgraphinvariants-*.whl' -delete
CARGO_NET_OFFLINE=true python3 -m pip wheel --quiet --no-deps --no-build-isolation --no-index -w "$wheel_dir" ./python
wheels=$(find "$wheel_dir" -name 'pyrmgraphinvariants-0.1.0-py3-none-*.whl')
[ "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 ] || { echo "expected exactly one pyrmgraphinvariants wheel: $wheels"; exit 1; }
case "$wheels" in *-any.whl) echo "wheel must be platform-specific: $wheels"; exit 1 ;; esac
python3 -m zipfile -l "$wheels" | grep -c 'pyrmgraphinvariants/_lib/' >/dev/null || { echo "wheel lacks pyrmgraphinvariants/_lib/"; exit 1; }
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$wheels"
replay_test="$PWD/python/tests/test_replay.py"
results="$PWD/target/python/fixture_results.tsv"
venv_python="$PWD/target/wheel-venv/bin/python"
(cd target && env -u RICEMATH_GRAPH_INVARIANTS_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_GRAPH_INVARIANTS_RESULTS="$results" "$venv_python" -m pytest -q -p no:cacheprovider --rootdir . "$replay_test")
