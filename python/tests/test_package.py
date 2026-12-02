"""Given the package, when inspected or imported, then its public contract holds."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import ricemath_graph_invariants as gi


def test_public_contract() -> None:
    """Given stubs and Cargo metadata, when inspected, then signatures/version agree."""
    root = Path(__file__).resolve().parents[2]
    tree = ast.parse((root / "python/ricemath_graph_invariants/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in gi.__all__:
        if name == "__version__":
            assert any(
                isinstance(node, ast.AnnAssign) and node.target.id == name for node in tree.body
            )
            continue
        node = declarations[name]
        if isinstance(node, ast.FunctionDef):
            assert list(inspect.signature(getattr(gi, name)).parameters) == [
                arg.arg for arg in node.args.args
            ]
        elif name == "Graph":
            assert list(inspect.signature(gi.Graph).parameters) == ["n", "adjacency"]
    version = next(
        line.split('"')[1]
        for line in (root / "Cargo.toml").read_text().splitlines()
        if line.startswith("version =")
    )
    assert gi.__version__ == version


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when imported, then the loader identifies both paths."""
    missing = str(tmp_path / "missing-library")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_graph_invariants"],
        env={**os.environ, "RICEMATH_GRAPH_INVARIANTS_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert "target/release/" in result.stderr
