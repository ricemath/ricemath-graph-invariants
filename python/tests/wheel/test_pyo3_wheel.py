"""The installed maturin wheel: pyo3 module in use, ctypes fallback, stubs, contents, workflow.

Scenarios of pyo3_wheel ('installed wheel uses the pyo3 module', 'fallback to the ctypes layer',
'wheel contents', 'workflow publishes on a py-v tag') and pyo3_parity ('stubs match the
module'). This project runs plain pytest; the scenario names are in the docstrings. The gate
wheel step runs this file with the wheel venv interpreter and RICEMATH_WHEEL set.
"""

import ast
import importlib
import inspect
import os
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathgraphinvariants as gi
import pytest

ROOT = Path(__file__).resolve().parents[3]
PYO3 = "pyrmathgraphinvariants._native_pyo3"
PUBLIC: list[str] = list(vars(gi)["__all__"])


def _stub_functions() -> dict[str, list[tuple[str, str | None]]]:
    """Return each stub function with its (parameter, default source) list."""
    tree = ast.parse((ROOT / "python" / "pyrmathgraphinvariants" / "__init__.pyi").read_text())
    out = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            args = node.args.args
            defaults = [None] * (len(args) - len(node.args.defaults)) + [
                ast.unparse(d) for d in node.args.defaults
            ]
            out[node.name] = [(a.arg, d) for a, d in zip(args, defaults, strict=True)]
    return out


def test_installed_wheel_uses_pyo3_module() -> None:
    """Scenario 'installed wheel uses the pyo3 module'."""
    module = sys.modules[PYO3]
    assert gi.BACKEND == "pyo3"
    assert Path(str(module.__file__)).name.startswith("_native_pyo3")
    assert "site-packages" in str(module.__file__)
    for name in PUBLIC:
        if name != "LibraryNotFoundError":
            assert getattr(gi, name) is getattr(module, name), name
    assert gi.chromatic_number(gi.petersen()) == 3


def test_fallback_to_ctypes_layer(monkeypatch: pytest.MonkeyPatch) -> None:
    """Scenario 'fallback to the ctypes layer': a blocked pyo3 import gives the same names."""
    for name in [n for n in sys.modules if n.startswith("pyrmathgraphinvariants")]:
        monkeypatch.delitem(sys.modules, name)
    monkeypatch.setitem(sys.modules, PYO3, None)
    fallback = importlib.import_module("pyrmathgraphinvariants")
    assert fallback is not gi
    assert fallback.BACKEND == "ctypes"
    assert sorted(fallback.__all__) == sorted(PUBLIC)
    assert all(hasattr(fallback, name) for name in PUBLIC)
    assert fallback.chromatic_number.__module__ == "pyrmathgraphinvariants._functions"
    assert fallback.chromatic_number(fallback.petersen()) == 3
    errors = sys.modules["pyrmathgraphinvariants._errors"]
    assert fallback.GraphInvariantsError is errors.GraphInvariantsError
    with pytest.raises(fallback.InvalidInputError):
        fallback.adjacency_spectrum(fallback.Graph(33, (0,) * 32))
    assert fallback.__version__ == gi.__version__


def test_stubs_match_module() -> None:
    """Scenario 'stubs match the module': each pyo3 function matches its stub signature."""
    module = sys.modules[PYO3]
    stubs = _stub_functions()
    functions = sorted(n for n in PUBLIC if inspect.isbuiltin(getattr(module, n, None)))
    assert functions == sorted(stubs)
    for name in functions:
        parameters = inspect.signature(getattr(module, name)).parameters.values()
        shape = [
            (p.name, None if p.default is inspect.Parameter.empty else repr(p.default))
            for p in parameters
        ]
        assert shape == stubs[name], name
    stub_text = (ROOT / "python" / "pyrmathgraphinvariants" / "__init__.pyi").read_text()
    for name in PUBLIC:
        assert name in stub_text, name


def test_wheel_contents() -> None:
    """Scenario 'wheel contents': maturin pyo3 abi3 settings; both layers are in the wheel."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    maturin = project["tool"]["maturin"]
    assert project["build-system"]["build-backend"] == "maturin"
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == PYO3
    # The default feature `abi3` of pyo3/Cargo.toml selects abi3-py311 for the normal build.
    cargo = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text(encoding="utf-8"))
    assert cargo["features"]["default"] == ["abi3"]
    assert cargo["features"]["abi3"] == ["pyo3/abi3-py311"]
    wheel = Path(os.environ["RICEMATH_WHEEL"])
    assert "-cp311-abi3-" in wheel.name
    names = zipfile.ZipFile(wheel).namelist()
    with zipfile.ZipFile(wheel) as archive:
        for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
            assert any(item.endswith(f"/{name}") for item in names), name
            packaged_name = next(item for item in names if item.endswith(f"/{name}"))
            assert archive.read(packaged_name) == (ROOT / name).read_bytes(), (
                f"wheel {name} matches the root file"
            )
    assert any(n.startswith("pyrmathgraphinvariants/_native_pyo3.") for n in names)
    assert any(n.startswith("pyrmathgraphinvariants/_lib/") for n in names)
    for part in ("__init__.py", "__init__.pyi", "_native.py", "_errors.py", "_functions.py"):
        assert f"pyrmathgraphinvariants/{part}" in names, part
    assert "pyrmathgraphinvariants/_polynomials.py" in names


def test_workflow_publishes_on_py_tag() -> None:
    """Scenario 'workflow publishes on a py-v tag': platforms, pins, trusted publishing."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    assert '"$py/python" -m maturin build --release --locked --out ../wheelhouse' in text
    assert "python -m maturin build --release --locked --out ../wheelhouse" in text
    assert "pypa/gh-action-pypi-publish@" in text
    assert "cibuildwheel" not in text
    for platform in (
        'name: linux-x86_64, os: ubuntu-24.04, image: "quay.io/pypa/manylinux2014_x86_64"',
        'name: linux-aarch64, os: ubuntu-24.04-arm, image: "quay.io/pypa/manylinux2014_aarch64"',
        'name: linux-i686, os: ubuntu-24.04, image: "quay.io/pypa/manylinux2014_i686"',
        'name: musllinux-x86_64, os: ubuntu-24.04, image: "quay.io/pypa/musllinux_1_2_x86_64"',
        (
            "name: musllinux-aarch64, os: ubuntu-24.04-arm, "
            'image: "quay.io/pypa/musllinux_1_2_aarch64"'
        ),
        "name: macos-x86_64, os: macos-15-intel, arch: x64",
        "name: macos-arm64, os: macos-15, arch: arm64",
        "name: windows-x64, os: windows-2025, arch: x64",
        "name: windows-arm64, os: windows-11-arm, arch: arm64",
    ):
        assert platform in text, platform
    assert "secrets." not in text
    assert 'tags: ["py-v*"]' in text
    assert text.count("id-token: write") == 1
    assert text.index("id-token: write") > text.index("\n  publish:\n")
    lowered = text.lower()
    assert "twine" not in lowered
    assert "maturin publish" not in lowered
    assert "maturin upload" not in lowered
