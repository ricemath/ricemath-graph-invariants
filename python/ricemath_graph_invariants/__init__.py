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
empty = vars(_functions)["empty"]
path = vars(_functions)["path"]
cycle = vars(_functions)["cycle"]
complete = vars(_functions)["complete"]
star = vars(_functions)["star"]
wheel = vars(_functions)["wheel"]
hypercube = vars(_functions)["hypercube"]
complete_bipartite = vars(_functions)["complete_bipartite"]
grid = vars(_functions)["grid"]
petersen = vars(_functions)["petersen"]
from_edges = vars(_functions)["from_edges"]
chromatic_number = vars(_functions)["chromatic_number"]
independence_number = vars(_functions)["independence_number"]
clique_number = vars(_functions)["clique_number"]
component_count = vars(_functions)["component_count"]
diameter = vars(_functions)["diameter"]
radius = vars(_functions)["radius"]
girth = vars(_functions)["girth"]
triangle_count = vars(_functions)["triangle_count"]
wiener_index = vars(_functions)["wiener_index"]
perfect_matching_count = vars(_functions)["perfect_matching_count"]
spanning_tree_count = vars(_functions)["spanning_tree_count"]
labeled_graph_count = vars(_functions)["labeled_graph_count"]
connected_labeled_graph_count = vars(_functions)["connected_labeled_graph_count"]
labeled_tree_count = vars(_functions)["labeled_tree_count"]
unlabeled_graph_count = vars(_functions)["unlabeled_graph_count"]
unlabeled_tree_count = vars(_functions)["unlabeled_tree_count"]
characteristic_polynomial = vars(_polynomials)["characteristic_polynomial"]
laplacian_characteristic_polynomial = vars(_polynomials)["laplacian_characteristic_polynomial"]
chromatic_polynomial = vars(_polynomials)["chromatic_polynomial"]
matching_polynomial = vars(_polynomials)["matching_polynomial"]
independence_polynomial = vars(_polynomials)["independence_polynomial"]
clique_polynomial = vars(_polynomials)["clique_polynomial"]
tutte_polynomial = vars(_polynomials)["tutte_polynomial"]
adjacency_spectrum = vars(_polynomials)["adjacency_spectrum"]
adjacency_spectrum_f32 = vars(_polynomials)["adjacency_spectrum_f32"]
laplacian_spectrum = vars(_polynomials)["laplacian_spectrum"]
laplacian_spectrum_f32 = vars(_polynomials)["laplacian_spectrum_f32"]
signless_laplacian_spectrum = vars(_polynomials)["signless_laplacian_spectrum"]
signless_laplacian_spectrum_f32 = vars(_polynomials)["signless_laplacian_spectrum_f32"]
normalized_laplacian_spectrum = vars(_polynomials)["normalized_laplacian_spectrum"]
normalized_laplacian_spectrum_f32 = vars(_polynomials)["normalized_laplacian_spectrum_f32"]
