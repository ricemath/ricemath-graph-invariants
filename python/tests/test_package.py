"""Given the package, when inspected or imported, then its public contract holds."""

import ast
import inspect
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pyrmathgraphinvariants as gi


def test_public_contract() -> None:
    """Given stubs and Cargo metadata, when inspected, then signatures/version agree."""
    root = Path(__file__).resolve().parents[2]
    tree = ast.parse((root / "python/pyrmathgraphinvariants/__init__.pyi").read_text())
    nodes = list(ast.walk(tree))
    names = {getattr(n, "name", getattr(n, "id", getattr(n, "asname", ""))) for n in nodes}
    assert set(vars(gi)["__all__"]) <= names
    for node in nodes:
        if isinstance(node, ast.FunctionDef):
            expected = [arg.arg for arg in node.args.args]
            assert list(inspect.signature(getattr(gi, node.name)).parameters) == expected
    assert list(inspect.signature(gi.Graph).parameters) == ["n", "adjacency"]
    metadata = (root / "Cargo.toml").read_text()
    assert gi.__version__ == metadata.split('version = "', 1)[1].split('"', 1)[0]


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the loader identifies both paths."""
    missing = str(tmp_path / "missing-library")
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathgraphinvariants"],
        env={**os.environ, "RICEMATH_GRAPH_INVARIANTS_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        shell=False,
    )
    assert result.returncode != 0
    assert all(
        text in result.stderr for text in ("LibraryNotFoundError", missing, "target/release/")
    )


def test_public_types_are_complete() -> None:
    """Given the typed package, when pyright verifies exports, then every public name is typed."""
    root = Path(__file__).resolve().parents[2]
    pyright = shutil.which("pyright")
    assert pyright is not None, "pyright is a required gate prerequisite"
    # The executable is resolved from PATH and all arguments are fixed literals.
    result = subprocess.run(
        [pyright, "--verifytypes", "pyrmathgraphinvariants", "--ignoreexternal"],
        cwd=root,
        env={**os.environ, "PYTHONPATH": str(root / "python")},
        capture_output=True,
        text=True,
        check=False,
        shell=False,
        timeout=45,
    )
    assert result.returncode == 0, result.stdout + result.stderr
    assert "Type completeness score: 100%" in result.stdout
