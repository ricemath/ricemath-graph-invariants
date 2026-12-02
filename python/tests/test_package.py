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
    declarations = {getattr(node, "name", ""): node for node in tree.body}
    names = {
        getattr(node, "name", getattr(node, "id", getattr(node, "asname", "")))
        for node in ast.walk(tree)
    }
    assert set(gi.__all__) <= names
    for name, node in declarations.items():
        if isinstance(node, ast.FunctionDef):
            expected = [arg.arg for arg in node.args.args]
            assert list(inspect.signature(getattr(gi, name)).parameters) == expected
    assert list(inspect.signature(gi.Graph).parameters) == ["n", "adjacency"]
    metadata = (root / "Cargo.toml").read_text()
    assert gi.__version__ == metadata.split('version = "', 1)[1].split('"', 1)[0]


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
