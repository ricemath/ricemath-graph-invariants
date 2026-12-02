"""Exact graph invariants through the repository C library (Python 3.10+)."""

from . import _functions, _polynomials
from ._errors import GraphInvariantsError, InvalidInputError, NoValueError, NullPointerError
from ._functions import Graph
from ._native import LIB, LibraryNotFoundError
from ._polynomials import Tutte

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
    "adjacency_spectrum",
    "adjacency_spectrum_f32",
    "characteristic_polynomial",
    "chromatic_number",
    "chromatic_polynomial",
    "clique_number",
    "clique_polynomial",
    "complete",
    "complete_bipartite",
    "component_count",
    "connected_labeled_graph_count",
    "cycle",
    "diameter",
    "empty",
    "from_edges",
    "girth",
    "grid",
    "hypercube",
    "independence_number",
    "independence_polynomial",
    "labeled_graph_count",
    "labeled_tree_count",
    "laplacian_characteristic_polynomial",
    "laplacian_spectrum",
    "laplacian_spectrum_f32",
    "matching_polynomial",
    "normalized_laplacian_spectrum",
    "normalized_laplacian_spectrum_f32",
    "path",
    "perfect_matching_count",
    "petersen",
    "radius",
    "signless_laplacian_spectrum",
    "signless_laplacian_spectrum_f32",
    "spanning_tree_count",
    "star",
    "triangle_count",
    "tutte_polynomial",
    "unlabeled_graph_count",
    "unlabeled_tree_count",
    "wheel",
    "wiener_index",
]
empty = _functions.empty
path = _functions.path
cycle = _functions.cycle
complete = _functions.complete
star = _functions.star
wheel = _functions.wheel
hypercube = _functions.hypercube
complete_bipartite = _functions.complete_bipartite
grid = _functions.grid
petersen = _functions.petersen
from_edges = _functions.from_edges
chromatic_number = _functions.chromatic_number
independence_number = _functions.independence_number
clique_number = _functions.clique_number
component_count = _functions.component_count
diameter = _functions.diameter
radius = _functions.radius
girth = _functions.girth
triangle_count = _functions.triangle_count
wiener_index = _functions.wiener_index
perfect_matching_count = _functions.perfect_matching_count
spanning_tree_count = _functions.spanning_tree_count
labeled_graph_count = _functions.labeled_graph_count
connected_labeled_graph_count = _functions.connected_labeled_graph_count
labeled_tree_count = _functions.labeled_tree_count
unlabeled_graph_count = _functions.unlabeled_graph_count
unlabeled_tree_count = _functions.unlabeled_tree_count
characteristic_polynomial = _polynomials.characteristic_polynomial
laplacian_characteristic_polynomial = _polynomials.laplacian_characteristic_polynomial
chromatic_polynomial = _polynomials.chromatic_polynomial
matching_polynomial = _polynomials.matching_polynomial
independence_polynomial = _polynomials.independence_polynomial
clique_polynomial = _polynomials.clique_polynomial
tutte_polynomial = _polynomials.tutte_polynomial
adjacency_spectrum = _polynomials.adjacency_spectrum
adjacency_spectrum_f32 = _polynomials.adjacency_spectrum_f32
laplacian_spectrum = _polynomials.laplacian_spectrum
laplacian_spectrum_f32 = _polynomials.laplacian_spectrum_f32
signless_laplacian_spectrum = _polynomials.signless_laplacian_spectrum
signless_laplacian_spectrum_f32 = _polynomials.signless_laplacian_spectrum_f32
normalized_laplacian_spectrum = _polynomials.normalized_laplacian_spectrum
normalized_laplacian_spectrum_f32 = _polynomials.normalized_laplacian_spectrum_f32
