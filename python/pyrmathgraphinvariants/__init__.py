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
Graph = vars(_impl)["Graph"]
GraphInvariantsError = vars(_impl)["GraphInvariantsError"]
InvalidInputError = vars(_impl)["InvalidInputError"]
NoValueError = vars(_impl)["NoValueError"]
NullPointerError = vars(_impl)["NullPointerError"]
Tutte = vars(_impl)["Tutte"]
__version__ = vars(_impl)["__version__"]
adjacency_spectrum = vars(_impl)["adjacency_spectrum"]
adjacency_spectrum_f32 = vars(_impl)["adjacency_spectrum_f32"]
characteristic_polynomial = vars(_impl)["characteristic_polynomial"]
chromatic_number = vars(_impl)["chromatic_number"]
chromatic_polynomial = vars(_impl)["chromatic_polynomial"]
clique_number = vars(_impl)["clique_number"]
clique_polynomial = vars(_impl)["clique_polynomial"]
complete = vars(_impl)["complete"]
complete_bipartite = vars(_impl)["complete_bipartite"]
component_count = vars(_impl)["component_count"]
connected_labeled_graph_count = vars(_impl)["connected_labeled_graph_count"]
cycle = vars(_impl)["cycle"]
diameter = vars(_impl)["diameter"]
empty = vars(_impl)["empty"]
from_edges = vars(_impl)["from_edges"]
girth = vars(_impl)["girth"]
grid = vars(_impl)["grid"]
hypercube = vars(_impl)["hypercube"]
independence_number = vars(_impl)["independence_number"]
independence_polynomial = vars(_impl)["independence_polynomial"]
labeled_graph_count = vars(_impl)["labeled_graph_count"]
labeled_tree_count = vars(_impl)["labeled_tree_count"]
laplacian_characteristic_polynomial = vars(_impl)["laplacian_characteristic_polynomial"]
laplacian_spectrum = vars(_impl)["laplacian_spectrum"]
laplacian_spectrum_f32 = vars(_impl)["laplacian_spectrum_f32"]
matching_polynomial = vars(_impl)["matching_polynomial"]
normalized_laplacian_spectrum = vars(_impl)["normalized_laplacian_spectrum"]
normalized_laplacian_spectrum_f32 = vars(_impl)["normalized_laplacian_spectrum_f32"]
path = vars(_impl)["path"]
perfect_matching_count = vars(_impl)["perfect_matching_count"]
petersen = vars(_impl)["petersen"]
radius = vars(_impl)["radius"]
signless_laplacian_spectrum = vars(_impl)["signless_laplacian_spectrum"]
signless_laplacian_spectrum_f32 = vars(_impl)["signless_laplacian_spectrum_f32"]
spanning_tree_count = vars(_impl)["spanning_tree_count"]
star = vars(_impl)["star"]
triangle_count = vars(_impl)["triangle_count"]
tutte_polynomial = vars(_impl)["tutte_polynomial"]
unlabeled_graph_count = vars(_impl)["unlabeled_graph_count"]
unlabeled_tree_count = vars(_impl)["unlabeled_tree_count"]
wheel = vars(_impl)["wheel"]
wiener_index = vars(_impl)["wiener_index"]
