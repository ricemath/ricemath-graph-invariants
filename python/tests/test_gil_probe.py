"""Given the GIL probe, when the package is imported in a fresh process, then the GIL state holds."""

import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest
from gil_probe import same_or_off

PROBE = Path(__file__).with_name("gil_probe.py")
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_does_not_change_the_gil() -> None:
    """Given a fresh process, when the package is imported, then the two GIL values are as expected."""
    if not hasattr(sys, "_is_gil_enabled"):
        pytest.skip("sys._is_gil_enabled does not exist")
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, check=True, timeout=60
    )
    before, after = (value == "1" for value in done.stdout.split())
    assert same_or_off(before, after, FREE_THREADED)
    if FREE_THREADED:
        assert (before, after) == (False, False)


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then the function says no."""
    assert not same_or_off(False, True, free_threaded=False)
    assert not same_or_off(True, False, free_threaded=False)
    assert not same_or_off(True, True, free_threaded=True)
    assert not same_or_off(False, True, free_threaded=True)
    assert same_or_off(True, True, free_threaded=False)
    assert same_or_off(False, False, free_threaded=True)
