"""Given the GIL probe, when the package is imported in a fresh process, then the state holds."""

import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest
from gil_probe import GIL, holds

PROBE = Path(__file__).with_name("gil_probe.py")
FREE_THREADED = int(bool(sysconfig.get_config_var("Py_GIL_DISABLED")))


def test_import_does_not_change_the_gil() -> None:
    """Given a fresh process, when the package is imported, then the two values are right."""
    if not hasattr(sys, GIL):
        pytest.skip("sys._is_gil_enabled does not exist")
    done = subprocess.run(
        [sys.executable, "-"],
        input=PROBE.read_text(encoding="utf-8"),
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    pair = tuple(int(value) for value in done.stdout.split())
    assert holds((pair[0], pair[1]), FREE_THREADED) == 1
    if FREE_THREADED:
        assert pair == (0, 0)


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then the function says no."""
    assert holds((0, 1), 0) == 0
    assert holds((1, 0), 0) == 0
    assert holds((1, 1), 1) == 0
    assert holds((0, 1), 1) == 0
    assert holds((1, 1), 0) == 1
    assert holds((0, 0), 1) == 1
