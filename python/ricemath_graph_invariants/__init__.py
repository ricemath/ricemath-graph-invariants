"""Exact graph invariants through the repository C library (Python 3.10+)."""

from . import _functions
from ._errors import GraphInvariantsError, InvalidInputError, NoValueError, NullPointerError
from ._functions import Graph
from ._native import CONSTRUCTORS, INTEGERS, LIB, LibraryNotFoundError

__version__ = LIB.rm_graphinv_version().decode()
_PUBLIC = "Graph GraphInvariantsError InvalidInputError LibraryNotFoundError NoValueError NullPointerError"
__all__ = [*_PUBLIC.split(), "__version__", *CONSTRUCTORS, *INTEGERS]
for _name in (*CONSTRUCTORS, *INTEGERS):
    globals()[_name] = getattr(_functions, _name)
