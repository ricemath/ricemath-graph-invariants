"""Given the package, when assistant.json is opened, then it equals the docs copy."""

import json
from importlib.resources import files
from pathlib import Path


def test_assistant_json_in_package() -> None:
    """Given the installed package, when opened, then the file is the docs copy."""
    text = files("pyrmathgraphinvariants").joinpath("assistant.json").read_text(encoding="utf-8")
    root = Path(__file__).resolve().parents[2]
    assert text == (root / "docs/assistant/functions.json").read_text(encoding="utf-8")
    names = [e["function"] for e in json.loads(text)["functions"]]
    assert names == sorted(names)
