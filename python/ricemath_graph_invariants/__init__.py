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
    "empty",
    "path",
    "cycle",
    "complete",
    "star",
    "wheel",
    "hypercube",
    "complete_bipartite",
    "grid",
    "petersen",
    "from_edges",
    "chromatic_number",
    "independence_number",
    "clique_number",
    "component_count",
    "diameter",
    "radius",
    "girth",
    "triangle_count",
    "wiener_index",
    "perfect_matching_count",
    "spanning_tree_count",
    "labeled_graph_count",
    "connected_labeled_graph_count",
    "labeled_tree_count",
    "unlabeled_graph_count",
    "unlabeled_tree_count",
    "characteristic_polynomial",
    "laplacian_characteristic_polynomial",
    "chromatic_polynomial",
    "matching_polynomial",
    "independence_polynomial",
    "clique_polynomial",
    "tutte_polynomial",
    "adjacency_spectrum",
    "adjacency_spectrum_f32",
    "laplacian_spectrum",
    "laplacian_spectrum_f32",
    "signless_laplacian_spectrum",
    "signless_laplacian_spectrum_f32",
    "normalized_laplacian_spectrum",
    "normalized_laplacian_spectrum_f32",
]
for _name in (*CONSTRUCTORS, *INTEGERS):
    globals()[_name] = getattr(_functions, _name)
for _name in (*POLYNOMIALS, *SPECTRA):
    globals()[_name] = getattr(_polynomials, _name)
