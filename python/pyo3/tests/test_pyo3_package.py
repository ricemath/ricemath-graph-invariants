"""The pyo3 package manifest and its place outside the root workspace."""

import json
import os
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


def _toml(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def test_pyo3_package_is_outside_the_workspace() -> None:
    """Scenario 'pyo3 package is outside the workspace'."""
    root = _toml(ROOT / "Cargo.toml")["workspace"]
    assert root["exclude"] == ["python/pyo3"]
    assert root["members"] == ["capi", "wasm"]
    metadata = json.loads(Path(os.environ["RICEMATH_ROOT_METADATA"]).read_text(encoding="utf-8"))
    members = {p["manifest_path"] for p in metadata["packages"]}
    assert all("python/pyo3" not in m for m in members)
    assert len(members) == 3


def test_pyo3_manifest_settings() -> None:
    """Scenario 'pyo3 manifest settings'."""
    manifest = _toml(ROOT / "python" / "pyo3" / "Cargo.toml")
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert pyo3["version"].count(".") == 2
    assert sorted(pyo3["features"]) == ["extension-module"]
    assert manifest["features"] == {
        "default": ["abi3"],
        "abi3": ["pyo3/abi3-py311"],
        "free-threaded": [],
    }
    assert manifest["dependencies"]["ricemath-graph-invariants"] == {"path": "../.."}
    assert manifest["lints"] == {"workspace": True}
    root_lints = _toml(ROOT / "Cargo.toml")["workspace"]["lints"]
    assert manifest["workspace"]["lints"] == root_lints
    assert (ROOT / "python" / "pyo3" / "Cargo.lock").is_file()
