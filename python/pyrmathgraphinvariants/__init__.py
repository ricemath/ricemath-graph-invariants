"""Exact graph invariants: the compiled pyo3 module, else the ctypes layer (Python 3.11+).

The wheel holds both. `import pyrmathgraphinvariants` uses `pyrmathgraphinvariants._native_pyo3`
when it imports; else it uses the ctypes layer over the bundled C library. The public names
are the same in both cases; `BACKEND` names the one in use.
"""

from types import ModuleType

from ._native import LibraryNotFoundError

_impl: ModuleType
try:
    from . import _native_pyo3 as _impl  # type: ignore[attr-defined, no-redef]
except ImportError:
    from . import _functions, _polynomials

    _impl = ModuleType("pyrmathgraphinvariants._ctypes")
    vars(_impl).update(vars(_functions))
    vars(_impl).update(vars(_polynomials))
    from . import _errors as _ctypes_errors
    from ._native import LIB

    for _name in ("GraphInvariantsError", "InvalidInputError", "NoValueError", "NullPointerError"):
        setattr(_impl, _name, getattr(_ctypes_errors, _name))
    vars(_impl).update(__version__=LIB.rm_graphinv_version().decode())
    BACKEND = "ctypes"
else:
    BACKEND = "pyo3"

__all__ = [
    "Graph",
    "GraphInvariantsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "Tutte",
    "__version__",
    "acyclic_orientation_count",
    "adjacency_spectrum",
    "adjacency_spectrum_f32",
    "center",
    "characteristic_polynomial",
    "chromatic_index",
    "chromatic_number",
    "chromatic_polynomial",
    "clique_number",
    "clique_polynomial",
    "closed_walk_count",
    "complete",
    "complete_bipartite",
    "component_count",
    "connected_labeled_graph_count",
    "cycle",
    "degree_distance",
    "diameter",
    "distance_characteristic_polynomial",
    "domination_number",
    "domination_polynomial",
    "eccentricity",
    "edge_cover_number",
    "empty",
    "flow_polynomial",
    "from_edges",
    "girth",
    "grid",
    "gutman_index",
    "hosoya_index",
    "hyper_wiener_index",
    "hypercube",
    "independence_number",
    "independence_polynomial",
    "independent_domination_number",
    "is_bipartite",
    "labeled_bicoloured_graph_count",
    "labeled_even_graph_count",
    "labeled_forest_count",
    "labeled_graph_count",
    "labeled_rooted_tree_count",
    "labeled_tree_count",
    "laplacian_characteristic_polynomial",
    "laplacian_spectrum",
    "laplacian_spectrum_f32",
    "line_graph",
    "matching_number",
    "matching_polynomial",
    "maximum_matching",
    "normalized_laplacian_spectrum",
    "normalized_laplacian_spectrum_f32",
    "odd_girth",
    "path",
    "perfect_matching_count",
    "periphery",
    "petersen",
    "proper_colouring_count",
    "radius",
    "reliability_polynomial",
    "seidel_characteristic_polynomial",
    "signless_laplacian_characteristic_polynomial",
    "signless_laplacian_spectrum",
    "signless_laplacian_spectrum_f32",
    "spanning_tree_count",
    "star",
    "triangle_count",
    "tutte_polynomial",
    "unlabeled_connected_graph_count",
    "unlabeled_forest_count",
    "unlabeled_graph_count",
    "unlabeled_rooted_tree_count",
    "unlabeled_tree_count",
    "vertex_cover_number",
    "walk_count",
    "wheel",
    "wiener_index",
]
Graph = vars(_impl)["Graph"]
GraphInvariantsError = vars(_impl)["GraphInvariantsError"]
InvalidInputError = vars(_impl)["InvalidInputError"]
LibraryNotFoundError = vars(_impl)["LibraryNotFoundError"]
NoValueError = vars(_impl)["NoValueError"]
NullPointerError = vars(_impl)["NullPointerError"]
Tutte = vars(_impl)["Tutte"]
__version__ = vars(_impl)["__version__"]
acyclic_orientation_count = vars(_impl)["acyclic_orientation_count"]
adjacency_spectrum = vars(_impl)["adjacency_spectrum"]
adjacency_spectrum_f32 = vars(_impl)["adjacency_spectrum_f32"]
center = vars(_impl)["center"]
characteristic_polynomial = vars(_impl)["characteristic_polynomial"]
chromatic_index = vars(_impl)["chromatic_index"]
chromatic_number = vars(_impl)["chromatic_number"]
chromatic_polynomial = vars(_impl)["chromatic_polynomial"]
clique_number = vars(_impl)["clique_number"]
clique_polynomial = vars(_impl)["clique_polynomial"]
closed_walk_count = vars(_impl)["closed_walk_count"]
complete = vars(_impl)["complete"]
complete_bipartite = vars(_impl)["complete_bipartite"]
component_count = vars(_impl)["component_count"]
connected_labeled_graph_count = vars(_impl)["connected_labeled_graph_count"]
cycle = vars(_impl)["cycle"]
degree_distance = vars(_impl)["degree_distance"]
diameter = vars(_impl)["diameter"]
distance_characteristic_polynomial = vars(_impl)["distance_characteristic_polynomial"]
domination_number = vars(_impl)["domination_number"]
domination_polynomial = vars(_impl)["domination_polynomial"]
eccentricity = vars(_impl)["eccentricity"]
edge_cover_number = vars(_impl)["edge_cover_number"]
empty = vars(_impl)["empty"]
flow_polynomial = vars(_impl)["flow_polynomial"]
from_edges = vars(_impl)["from_edges"]
girth = vars(_impl)["girth"]
grid = vars(_impl)["grid"]
gutman_index = vars(_impl)["gutman_index"]
hosoya_index = vars(_impl)["hosoya_index"]
hyper_wiener_index = vars(_impl)["hyper_wiener_index"]
hypercube = vars(_impl)["hypercube"]
independence_number = vars(_impl)["independence_number"]
independence_polynomial = vars(_impl)["independence_polynomial"]
independent_domination_number = vars(_impl)["independent_domination_number"]
is_bipartite = vars(_impl)["is_bipartite"]
labeled_bicoloured_graph_count = vars(_impl)["labeled_bicoloured_graph_count"]
labeled_even_graph_count = vars(_impl)["labeled_even_graph_count"]
labeled_forest_count = vars(_impl)["labeled_forest_count"]
labeled_graph_count = vars(_impl)["labeled_graph_count"]
labeled_rooted_tree_count = vars(_impl)["labeled_rooted_tree_count"]
labeled_tree_count = vars(_impl)["labeled_tree_count"]
laplacian_characteristic_polynomial = vars(_impl)["laplacian_characteristic_polynomial"]
laplacian_spectrum = vars(_impl)["laplacian_spectrum"]
laplacian_spectrum_f32 = vars(_impl)["laplacian_spectrum_f32"]
line_graph = vars(_impl)["line_graph"]
matching_number = vars(_impl)["matching_number"]
matching_polynomial = vars(_impl)["matching_polynomial"]
maximum_matching = vars(_impl)["maximum_matching"]
normalized_laplacian_spectrum = vars(_impl)["normalized_laplacian_spectrum"]
normalized_laplacian_spectrum_f32 = vars(_impl)["normalized_laplacian_spectrum_f32"]
odd_girth = vars(_impl)["odd_girth"]
path = vars(_impl)["path"]
perfect_matching_count = vars(_impl)["perfect_matching_count"]
periphery = vars(_impl)["periphery"]
petersen = vars(_impl)["petersen"]
proper_colouring_count = vars(_impl)["proper_colouring_count"]
radius = vars(_impl)["radius"]
reliability_polynomial = vars(_impl)["reliability_polynomial"]
seidel_characteristic_polynomial = vars(_impl)["seidel_characteristic_polynomial"]
signless_laplacian_characteristic_polynomial = vars(_impl)["signless_laplacian_characteristic_polynomial"]
signless_laplacian_spectrum = vars(_impl)["signless_laplacian_spectrum"]
signless_laplacian_spectrum_f32 = vars(_impl)["signless_laplacian_spectrum_f32"]
spanning_tree_count = vars(_impl)["spanning_tree_count"]
star = vars(_impl)["star"]
triangle_count = vars(_impl)["triangle_count"]
tutte_polynomial = vars(_impl)["tutte_polynomial"]
unlabeled_connected_graph_count = vars(_impl)["unlabeled_connected_graph_count"]
unlabeled_forest_count = vars(_impl)["unlabeled_forest_count"]
unlabeled_graph_count = vars(_impl)["unlabeled_graph_count"]
unlabeled_rooted_tree_count = vars(_impl)["unlabeled_rooted_tree_count"]
unlabeled_tree_count = vars(_impl)["unlabeled_tree_count"]
vertex_cover_number = vars(_impl)["vertex_cover_number"]
walk_count = vars(_impl)["walk_count"]
wheel = vars(_impl)["wheel"]
wiener_index = vars(_impl)["wiener_index"]
