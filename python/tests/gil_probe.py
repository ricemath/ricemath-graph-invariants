"""Print the state of the GIL before and after the import of the package, in a fresh process.

Each value is 1 when the lock is on and 0 when it is off.
"""

import importlib
import sys

GIL = "_is_gil_enabled"


def state() -> tuple[int, int]:
    """Return the GIL state before and after the import of the package."""
    before = int(getattr(sys, GIL)())
    importlib.import_module("pyrmathgraphinvariants")
    return before, int(getattr(sys, GIL)())


def holds(pair: tuple[int, int], free_threaded: int) -> int:
    """Return 1 when the import kept the state, and a free-threaded Python has the lock off."""
    if free_threaded:
        return int(pair == (0, 0))
    return int(pair[0] == pair[1])


if __name__ == "__main__":
    print(*state())
