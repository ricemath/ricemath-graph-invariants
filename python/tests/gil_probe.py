"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import sys


def state() -> tuple[bool, bool]:
    """Return the GIL state before and after the import of the package."""
    before = sys._is_gil_enabled()
    import pyrmathgraphinvariants  # noqa: F401, PLC0415

    return before, sys._is_gil_enabled()


def same_or_off(before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import kept the GIL state, and a free-threaded Python has it off."""
    if free_threaded:
        return before is False and after is False
    return before == after


if __name__ == "__main__":
    first, last = state()
    print(int(first), int(last))
