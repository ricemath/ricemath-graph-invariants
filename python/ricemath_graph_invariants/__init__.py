"""Exact graph invariants through the repository C library (Python 3.10+)."""

from . import _functions, _polynomials
from ._errors import GraphInvariantsError, InvalidInputError, NoValueError, NullPointerError
from ._functions import Graph
from ._native import CONSTRUCTORS, INTEGERS, LIB, LibraryNotFoundError
from ._polynomials import POLYNOMIALS, SPECTRA, Tutte

__version__ = LIB.rm_graphinv_version().decode()
__all__ = [
    "Graph",
    "GraphInvariantsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "Tutte",
    "__version__",
]
__all__ += list(CONSTRUCTORS) + list(INTEGERS)
__all__ += list(POLYNOMIALS) + list(SPECTRA)
for _name in (*CONSTRUCTORS, *INTEGERS):
    globals()[_name] = getattr(_functions, _name)
for _name in (*POLYNOMIALS, *SPECTRA):
    globals()[_name] = getattr(_polynomials, _name)
