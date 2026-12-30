#!/usr/bin/env bash
# Install the Python source package into a new virtual environment with no built C library,
# then run the fixture replay on it.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# The results file is the fixture_results.tsv of the replay test (RICEMATH_GRAPH_INVARIANTS_RESULTS).
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
root="$(cd "$(dirname "$0")/../.." && pwd)"
sdist_dir="$(cd "$1" && pwd)"
results="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
shopt -s nullglob
archives=("$sdist_dir"/pyrmathgraphinvariants-*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one source package in $sdist_dir" >&2; exit 1; }
tmp="$(mktemp -d)"
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)" "$tmp"' EXIT
unset RICEMATH_GRAPH_INVARIANTS_LIB PYTHONPATH
python3 -m venv --system-site-packages "$tmp/venv"
py="$tmp/venv/bin/python"
[ -x "$py" ] || py="$tmp/venv/Scripts/python"
if python3 -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "${archives[0]}"
else
  # maturin is only a program here: unpack the archive, build the wheel and install it.
  mkdir -p "$tmp/src" "$tmp/wheels"
  python3 -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${archives[0]}" "$tmp/src"
  (cd "$tmp/src"/pyrmathgraphinvariants-* && CARGO_TARGET_DIR="$tmp/target" maturin build --quiet --release --offline -o "$tmp/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$tmp/wheels" pyrmathgraphinvariants
fi
# Run from the temporary folder, so that only the installed package is seen.
cd "$tmp"
"$py" -I - <<'PY'
import importlib.util, pathlib, sys
spec = importlib.util.find_spec("pyrmathgraphinvariants")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    sys.exit(f"sdist_install_check: {package / '_lib'} exists in the install")
module = importlib.util.find_spec("pyrmathgraphinvariants._native_pyo3").origin
from pyrmathgraphinvariants import _native
if pathlib.Path(_native.LIB._name).resolve() != pathlib.Path(module).resolve():
    sys.exit(f"sdist_install_check: ctypes loaded {_native.LIB._name}, not the module file {module}")
print("sdist install: ctypes layer loaded", module)
PY
RICEMATH_GRAPH_INVARIANTS_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --rootdir "$tmp" "$root/python/tests/test_replay.py"
