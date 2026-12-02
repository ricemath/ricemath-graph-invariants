"""Check the documented Python example against its run and the C example."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_graph_invariants as gi

ROOT = Path(__file__).resolve().parents[2]


def _expected(document: str, example: str) -> str:
    text = (ROOT / document).read_text(encoding="utf-8")
    marked = text.split(f"<!-- expected output of {example} -->", 1)[1]
    lines = marked.splitlines()
    start = lines.index("```text") + 1
    end = lines.index("```", start)
    output = "\n".join(lines[start:end]) + "\n"
    assert output.strip(), "the expected output must not be empty"
    return output


def test_example_output() -> None:
    """Given the example, when run, then Python and C documented outputs agree."""
    result = subprocess.run(  # The command is the local example, with the gate environment.
        [sys.executable, str(ROOT / "python/examples/example.py")],
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    expected = _expected("docs/python.md", "python/examples/example.py")
    assert result.stdout == expected
    assert not result.stderr
    assert expected == _expected("docs/c-api.md", "capi/examples/example.c")


def test_documented_api_and_sections() -> None:
    """Given the document, when inspected, then its API and required sections exist."""
    text = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in text
    api = text.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    assert set(gi.__all__) <= set(re.findall(r"`([A-Za-z_]+)`", table))
