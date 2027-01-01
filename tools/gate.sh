#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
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

for tool in c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 pyright R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import setuptools, wheel' 2>/dev/null || fail "required Python modules setuptools and wheel are not installed"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"
require_tool eslint
require_tool prettier
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is not installed"
done

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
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

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins; Python version equals crate version"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "wheels workflow: before-script-linux changes the directory only in a subshell"
python3 -I tools/check_before_script_cd.py --self-test
python3 -I tools/check_before_script_cd.py

step "npm workflow: dry run on manual run, publish only for tag npm-v* from environment npm, tag/version check, sha pins (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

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

step "crates.io package: file list and size"
python3 -I - <<'PY'
import fnmatch
import subprocess
import tarfile
import tempfile
from pathlib import Path

ROOT = Path.cwd()

# Extra paths of the Cargo.toml include list that a test reads (include_str!): none.
EXTRA = ()
ROOT_FILES = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    raise SystemExit(f"crates.io package: {message}")


def allowed(path):
    if path in ROOT_FILES or path.split("/", 1)[0] in {"src", "tests", "examples"}:
        return "/" in path or path in ROOT_FILES
    return any(
        fnmatch.fnmatchcase(path, pattern) and path.count("/") == pattern.count("/")
        for pattern in EXTRA
    )


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline", "--config",
     f"patch.crates-io.ricemath-core.path='{ROOT / 'vendor/generated/num-core'}'"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
files = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in files:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in files:
        fail(f"required file missing from the package: {path}")
with tempfile.NamedTemporaryFile(suffix=".tar.gz") as archive:
    with tarfile.open(archive.name, "w:gz") as tar:
        for path in files:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive.name).stat().st_size
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(files)} files, archive {size} bytes")
PY

step "crates.io package: the unpacked package passes its own tests (no python3, node or git)"
pkg_root=$PWD
pkg_tmp=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="graphinv-package-"))')
pkg_cleanup() { python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$pkg_tmp"; }
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path='$pkg_root/vendor/generated/num-core'" >/dev/null || { pkg_rc=$?; pkg_cleanup; exit "$pkg_rc"; }
pkg_crates=(target/package/ricemath-graph-invariants-*.crate)
if [ "${#pkg_crates[@]}" -ne 1 ] || [ ! -f "${pkg_crates[0]}" ]; then pkg_cleanup; fail "expected exactly one .crate file"; fi
mkdir "$pkg_tmp/unpacked" "$pkg_tmp/bin"
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${pkg_crates[0]}" "$pkg_tmp/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool") || { pkg_cleanup; fail "package test needs $tool"; }
  ln -s "$tool_path" "$pkg_tmp/bin/$tool"
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_tmp/bin/$tool"
  chmod +x "$pkg_tmp/bin/$tool"
done
# CARGO_MANIFEST_DIR is baked into the test binaries; a cached build of an earlier folder would read a deleted path.
pkg_log="$pkg_tmp/test.log"
pkg_status=0
(cd "$pkg_tmp"/unpacked/ricemath-graph-invariants-* && export PATH="$pkg_tmp/bin" CARGO_TARGET_DIR="$pkg_root/target/package-test" && cargo clean --offline -p ricemath-graph-invariants && cargo test --offline --config "patch.crates-io.ricemath-core.path='$pkg_root/vendor/generated/num-core'") >"$pkg_log" 2>&1 || pkg_status=$?
pkg_total=$(python3 -I -c '
import re, sys
print(sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", open(sys.argv[1], errors="replace").read(), re.M)))
' "$pkg_log")
if [ "$pkg_status" -ne 0 ]; then
  python3 -I -c 'import sys; print(open(sys.argv[1], errors="replace").read()[-20000:])' "$pkg_log"
  pkg_cleanup
  fail "tests of the unpacked package failed (exit $pkg_status)"
fi
pkg_cleanup
echo "unpacked package: $pkg_total tests passed"
[ "$pkg_total" -gt 0 ] || fail "the unpacked package ran 0 tests"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "compiled package licence texts: NOTICE is current and language copies match"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE
cmp NOTICE python/NOTICE

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography: sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check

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
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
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
step "C library: parts list (SBOM) and pkg-config file of the C archive"
require_tool pkg-config
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-graph-invariants-capi "$sbom_dir/capi.cdx.json"
grep -q '"bomFormat": "CycloneDX"' "$sbom_dir/capi.cdx.json"
mkdir -p "$sbom_dir/pkg/include" "$sbom_dir/pkg/lib"
cp capi/include/*.h "$sbom_dir/pkg/include/"
cp target/release/libricemath_graph_invariants_capi.so "$sbom_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$sbom_dir/pkg" ricemath_graph_invariants_capi
PKG_CONFIG_PATH="$sbom_dir/pkg/lib/pkgconfig" pkg-config --exists ricemath_graph_invariants_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic $(PKG_CONFIG_PATH="$sbom_dir/pkg/lib/pkgconfig" pkg-config --cflags ricemath_graph_invariants_capi) capi/examples/example.c $(PKG_CONFIG_PATH="$sbom_dir/pkg/lib/pkgconfig" pkg-config --libs ricemath_graph_invariants_capi) -o "$sbom_dir/example-pc"
LD_LIBRARY_PATH="$sbom_dir/pkg/lib" "$sbom_dir/example-pc" > "$sbom_dir/example-pc.actual"
test -s "$sbom_dir/example-pc.actual"
step "Java: POM metadata, bundled jar replay, loader tests and strict Javadoc"
for tool in java javac javadoc jar; do
  require_tool "$tool"
done
bash java/check.sh
step "C#: binding tests, NuGet package, replay against the package"
require_tool dotnet
bash csharp/check.sh
bash csharp/pack.sh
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

step "Fortran: generated interfaces are current"
python3 -I fortran/tools/gen.py --check
step "Fortran: fpm build, fixture replay, comparison with C, example"
(
  cd fortran
  export LD_LIBRARY_PATH="$PWD/../target/release"
  FFLAGS_GATE="-std=f2018 -Wall -Wextra -Wimplicit-interface -Werror"
  fpm test --flag "$FFLAGS_GATE" --link-flag "-L$LD_LIBRARY_PATH"
  fpm run --example demo --flag "$FFLAGS_GATE" --link-flag "-L$LD_LIBRARY_PATH"
)
step "COBOL: generated test is current"
python3 -I cobol/tools/gen.py --check
step "COBOL: cobc builds the replay, spectra and example programs, and they run against the C library"
(
  mkdir -p target/cobol
  for prog in test/replay test/spectra example/demo; do
    cobc -x -free -fstatic-call -Wall -Werror -I cobol/copy -o "target/cobol/$(basename "$prog")" "cobol/$prog.cob" \
      -L target/release -Q "-Wl,--no-as-needed" -lricemath_graph_invariants_capi
  done
  export LD_LIBRARY_PATH="$PWD/target/release"
  cd cobol
  ../target/cobol/replay
  ../target/cobol/spectra
  ../target/cobol/demo > ../target/cobol/demo.actual
  sed -n '/^```text$/,/^```$/p' README.md | sed '1d;$d' | diff -u - ../target/cobol/demo.actual
)
step "WebAssembly: module builds; types check and fixture replay under Node, same words as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-graph-invariants-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_graph_invariants_wasm.wasm target/wasm/ricemath_graph_invariants_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_graph_invariants_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_graph_invariants_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/replay_oracle.mjs target/wasm/ricemath_graph_invariants_wasm.wasm
node wasm/tests/kinds.mjs target/wasm/ricemath_graph_invariants_wasm.wasm

step "WebAssembly: npm package, npm pack tarball installs offline; load() with no argument and load(bytes)"
bash wasm/build-npm.sh --offline --locked $J
node --test-reporter=spec wasm/tests/package.mjs target/wasm/fixture_results.tsv
node --test-reporter=spec wasm/tests/readme.mjs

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

step "Python: public type completeness (pyright)"
PYTHONPATH=python pyright --verifytypes pyrmathgraphinvariants --ignoreexternal
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/libricemath_graph_invariants_capi.so" RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider --ignore=python/tests/wheel python/tests
step "Python: pyo3 package build, clippy -D warnings, no unsafe, tests (python/pyo3)"
bash python/pyo3/check.sh
step "Python: keep.rs is current, source package holds the Rust sources and no built library, installs with no C library, 4-thread test, free-threaded check"
python3 -I tools/gen_keep.py --check
sdist_dir=target/sdist
mkdir -p "$sdist_dir"
find "$sdist_dir" -name 'pyrmathgraphinvariants-*.tar.gz' -delete
sdist_licences=$(mktemp -d)
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  mv "python/$licence" "$sdist_licences/$licence"
done
restore_sdist_licences() {
  for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
    mv "$sdist_licences/$licence" "python/$licence"
  done
}
trap restore_sdist_licences EXIT
(cd python && PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH" CARGO_NET_OFFLINE=true maturin sdist -o "../$sdist_dir")
restore_sdist_licences
trap - EXIT
python3 -I - "$sdist_dir" <<'PY'
import glob, sys, tarfile
(archive,) = glob.glob(sys.argv[1] + "/pyrmathgraphinvariants-*.tar.gz")
names = tarfile.open(archive).getnames()
root = names[0].split("/")[0]
BANNED = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
for banned in [n for n in names if n.endswith(BANNED)]:
    sys.exit(f"source package holds a built file: {banned}")
for required in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
                 "Cargo.lock", "python/pyo3/Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if f"{root}/{required}" not in names:
        sys.exit(f"source package lacks {required}")
if any("/_lib/" in n for n in names):
    sys.exit("source package holds _lib/")
PY
mkdir -p target/python
find python/pyrmathgraphinvariants/_lib -type f -delete 2>/dev/null || true
time bash tools/python/sdist_install_check.sh "$sdist_dir" "$PWD/target/python/fixture_results.tsv"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_GRAPH_INVARIANTS_LIB="$PWD/target/release/libricemath_graph_invariants_capi.so" RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests/test_threads_four.py
CARGO_TARGET_DIR="$PWD/target/pyo3" cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded
step "Python: maturin wheel build (pyo3 + ctypes), install, pyo3 module check and replay"
wheel_dir=target/wheels
mkdir -p "$wheel_dir" python/pyrmathgraphinvariants/_lib
find "$wheel_dir" -name 'pyrmathgraphinvariants-*.whl' -delete
# The ctypes fallback library goes into the wheel next to the pyo3 module (ignored by git).
cp target/release/libricemath_graph_invariants_capi.so python/pyrmathgraphinvariants/_lib/
bash tools/python/stage_licences.sh
(cd python && PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH" CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/../target/pyo3" \
  maturin build --quiet --release --offline --locked $J -o "../$wheel_dir")
python3 -I tools/python/check_wheel_licences.py "$wheel_dir"
wheels=$(find "$wheel_dir" -name 'pyrmathgraphinvariants-0.2.0-cp311-abi3-*.whl')
[ "$(printf '%s\n' "$wheels" | grep -c .)" -eq 1 ] || { echo "expected exactly one abi3 pyrmathgraphinvariants wheel: $wheels"; exit 1; }
# List the wheel once: `zipfile -l | grep -q` gets a broken pipe when grep stops at the first match.
wheel_listing=$(python3 -m zipfile -l "$wheels")
grep -q 'pyrmathgraphinvariants/_lib/' <<<"$wheel_listing" || { echo "wheel lacks pyrmathgraphinvariants/_lib/"; exit 1; }
grep -q 'pyrmathgraphinvariants/_native_pyo3' <<<"$wheel_listing" || { echo "wheel lacks pyrmathgraphinvariants/_native_pyo3"; exit 1; }
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$wheels"
venv_python="$PWD/target/wheel-venv/bin/python"
(cd target && env -u RICEMATH_GRAPH_INVARIANTS_LIB -u PYTHONPATH "$venv_python" -I -c 'import pyrmathgraphinvariants as gi, sys; m = sys.modules["pyrmathgraphinvariants._native_pyo3"]; assert gi.BACKEND == "pyo3" and gi.chromatic_number is m.chromatic_number, gi.BACKEND; print("pyo3 module in use:", m.__file__)')
replay_test="$PWD/python/tests/test_replay.py"
wheel_tests="$PWD/python/tests/wheel"
results="$PWD/target/python/fixture_results.tsv"
(cd target && env -u RICEMATH_GRAPH_INVARIANTS_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_GRAPH_INVARIANTS_RESULTS="$results" RICEMATH_WHEEL="$PWD/../$wheels" "$venv_python" -m pytest -q -p no:cacheprovider --rootdir . "$replay_test" "$wheel_tests")

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || { echo "Go module must use only the standard library"; exit 1; }
for copy in go/testdata/fixtures/*; do
  source="tests/fixtures/${copy##*/}"
  cmp -s "$source" "$copy" || fail "fixture files differ: $source and $copy"
done
(cd go && go build -tags ricemath_capi ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -tags ricemath_capi -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar HEAD go | tar -xf - -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/graph-invariants
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

# Ada steps. Every build goes to target/ada, so the tree stays clean.
ADA_OBJ="$PWD/target/ada"
ADA_LIB=ada/ricemath_graph_invariants.gpr
ADA_TESTS=ada/tests/tests.gpr
for tool in gnat gprbuild gprls gnatformat gnatcheck gnatprove; do
  require_tool "$tool"
done
gprls -P "$ADA_TESTS" -XRICEMATH_ADA_OBJ="$ADA_OBJ" >/dev/null 2>&1 || fail "required Ada library AUnit is not installed"
step "Ada: build with warnings as errors"
mkdir -p "$ADA_OBJ"
gprbuild -j2 -P "$ADA_LIB" -XRICEMATH_ADA_OBJ="$ADA_OBJ" -q
step "Ada: gnatformat --check"
gnatformat --check -P "$ADA_LIB" -XRICEMATH_ADA_OBJ="$ADA_OBJ"
step "Ada: gnatcheck"
gnatcheck -P "$ADA_LIB" -XRICEMATH_ADA_OBJ="$ADA_OBJ" -o "$ADA_OBJ/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules"
step "Ada: gnatprove level 2, silver, on the SPARK units"
gnatprove -P "$ADA_LIB" -XRICEMATH_ADA_OBJ="$ADA_OBJ" --level=2 --mode=silver --warnings=error -j2
step "Ada: AUnit tests for Float and Long_Float"
gprbuild -j2 -P "$ADA_TESTS" -XRICEMATH_ADA_OBJ="$ADA_OBJ" -q
"$ADA_OBJ/tests/test_runner"

perl_sources() {
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0
}
step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"; exit 1
    fi
    if [[ "$out" == *WARNING* || "$out" == *ERROR* ]]; then
      printf '%s\n' "$out"; exit 1
    fi
  fi
done < <(perl_sources)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
while IFS= read -r -d '' f; do
  perl -ne '
    if (/\#\#\s*no\s+critic\b/x) {
      if (!/\#\#\s+no\s+critic\s+\(
            [A-Za-z_]\w*(?:::\w+)+
            (?:\s*,\s*[A-Za-z_]\w*(?:::\w+)+)*
            \)\s+--\s+\S[^\r\n]*\s*\z/x) {
        die "$ARGV:$.: lint exception needs a named policy and -- reason\n";
      }
    }
  ' "$f"
done < <(find perl -type f -print0)
while IFS= read -r -d '' f; do
  perlcritic --profile perl/.perlcriticrc "$f"
done < <(perl_sources)

step "Perl: perltidy -st shows no change"
while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(perl_sources)

step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and tests outside the repository"
python3 -I - <<'PY_CPAN'
import shutil
import subprocess
import tarfile
import tempfile
from pathlib import Path

source = Path("perl").resolve()
with tempfile.TemporaryDirectory(prefix="graphinv-cpan-build-") as build_tmp:
    build = Path(build_tmp) / "dist"
    shutil.copytree(source, build)
    for command in (
        ["perl", "Makefile.PL"],
        ["make", "-j", "2", "distcheck"],
        ["make", "-j", "2", "dist"],
    ):
        subprocess.run(command, cwd=build, check=True)
    archive = build / "Math-RiceMath-GraphInvariants-v0.2.0.tar.gz"
    with tempfile.TemporaryDirectory(prefix="graphinv-cpan-test-") as test_tmp:
        with tarfile.open(archive) as package:
            package.extractall(test_tmp, filter="data")
        unpacked = Path(test_tmp) / "Math-RiceMath-GraphInvariants-v0.2.0"
        subprocess.run(["perl", "Makefile.PL"], cwd=unpacked, check=True)
        subprocess.run(["make", "-j", "2", "test"], cwd=unpacked, check=True)
PY_CPAN

step "MATLAB: generated files match the C header"
MATLAB_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generation: %s s\n' "$((SECONDS - MATLAB_START))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
MATLAB_START=$SECONDS
python3 -I -c 'import pathlib, re, sys
bad = [(str(p), i) for p in pathlib.Path("matlab").rglob("*.m")
       for i, line in enumerate(p.read_text().splitlines(), 1)
       if ("mh:ignore_style" in line and not re.search(r"mh:ignore_style -- \S", line))
       or ("pragma Justify" in line and not re.search(r"Justify\([^,]+,[^,]+,\s*\"[^\"\n]*\S[^\"\n]*\"\s*\);", line))]
for p, i in bad: print(f"{p}:{i}: MATLAB lint exception requires a reason")
sys.exit(bool(bad))'
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --single --ci matlab/; else "$tool" --single matlab/; fi
done
printf 'MATLAB miss_hit: %s s\n' "$((SECONDS - MATLAB_START))"
step "MATLAB: MEX gateway C lint"
MATLAB_START=$SECONDS
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
MATLAB_WARN=(-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer)
gcc -std=c99 "${MATLAB_WARN[@]}" "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -U__cplusplus "${MATLAB_INC[@]:0:3}" -I "$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
printf 'MATLAB C lint: %s s\n' "$((SECONDS - MATLAB_START))"
step "MATLAB: mkoctfile --mex build and Octave tests"
MATLAB_START=$SECONDS
cargo build --offline --locked $J --release -p ricemath-graph-invariants-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_graph_invariants_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_graphinvariants_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB build and tests: %s s\n' "$((SECONDS - MATLAB_START))"
EXCEL_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Exceptions require a named rule and an explanation.
while IFS= read -r -d '' f; do
  perl -ne 'if (/eslint-disable/ && !m{^\s*// eslint-disable-next-line [\w@/.-]+(?:,\s*[\w@/.-]+)* -- \S[^\r\n]*$}) { die "$ARGV:$.: lint exception needs a named rule and -- reason\n"; }' "$f"
done < <(find excel -type f -print0)
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi
step "Excel: custom functions under Node over the wasm module"
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results -- --excel > target/wasm/excel_results.tsv
RICEMATH_GRAPH_INVARIANTS_WASM="$PWD/target/wasm/ricemath_graph_invariants_wasm.wasm" RICEMATH_GRAPH_INVARIANTS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi
printf 'Excel steps: %s s\n' "$((SECONDS - EXCEL_START))"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# Keep the thread-local storage runtime inside the XLL; Excel supplies no libgcc DLL.
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
XLL_START=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-graph-invariants-capi
printf 'XLL static library: %s s\n' "$((SECONDS - XLL_START))"
XLL_START=$SECONDS
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-graph-invariants-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^.*native-static-libs: //p')
NATIVE=${NATIVE:-"-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"}
XLL_LIB="target/$XLL_TARGET/release/libricemath_graph_invariants_capi.a"
$XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_graphinvariants.xll
$XLL_CC $XLL_FLAGS -Wl,--export-all-symbols excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
printf 'XLL cross build: %s s\n' "$((SECONDS - XLL_START))"
XLL_START=$SECONDS
step "XLL: clang-tidy and cppcheck"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem /usr/x86_64-w64-mingw32/include -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
printf 'XLL lint: %s s\n' "$((SECONDS - XLL_START))"
XLL_START=$SECONDS
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-graph-invariants-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_graphinvariants.xll target/xll/fixture_results.tsv tests/fixtures
printf 'XLL wine harness (fresh or kept prefix): %s s\n' "$((SECONDS - XLL_START))"
step "R: build the package against the C library, run the testthat tests"
bash r/run_tests.sh
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
step "Basics: files, versions, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "user pages: plain words, footer, links (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
