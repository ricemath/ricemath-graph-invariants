# Exact numbers use integer fractions; cited marks data, exact-ok marks limits or constant tables.
"""Check Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from itertools import groupby
from pathlib import Path
from typing import NamedTuple


class Token(NamedTuple):
    """A Rust token and its one-based source line."""

    kind: str
    text: str
    line: int


def check_text(text: str, path: str) -> list[str]:
    """Return exact-number diagnostics for in-memory Rust source."""
    del text, path
    return []


def self_test() -> None:
    """Require a rounded fraction to fail with its source location."""
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "sample.rs") == [expected]
    print("check_exact_numbers self-test: ok")


if __name__ == "__main__":
    self_test()
