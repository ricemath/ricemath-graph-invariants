"""Given four threads, when they replay the fixture rows, then each result has the serial bits."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import load_fixture_rows
from test_threads import _outcome


def test_four_threads_equal_serial() -> None:
    """Given the replay rows, when four threads run them, then each result equals the serial one."""
    rows, _ = load_fixture_rows()
    serial = [_outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = [pool.submit(lambda: [_outcome(row) for row in rows]) for _ in range(4)]
        assert [run.result(timeout=60) for run in runs] == [serial] * 4


_PROBE = """
import sys
before = sys._is_gil_enabled()
import pyrmathgraphinvariants
print(int(before), int(sys._is_gil_enabled()))
"""


def test_import_keeps_the_gil_off() -> None:
    """Given a Python with the GIL off, when the package is imported, then the GIL stays off."""
    if not hasattr(sys, "_is_gil_enabled"):
        pytest.skip("sys._is_gil_enabled does not exist")
    first = subprocess.run(  # noqa: S603
        [sys.executable, "-c", _PROBE], capture_output=True, text=True, check=True, timeout=60
    )
    before, after = first.stdout.split()
    if before == "1":
        pytest.skip("the GIL is enabled before the import")
    assert after == "0"
