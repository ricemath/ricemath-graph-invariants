"""C ABI layouts and prototypes; no shared error state."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""


def load() -> ct.CDLL:
    """Load the override, the wheel library, the repository library or the pyo3 module file."""
    filename = {
        "darwin": "libricemath_graph_invariants_capi.dylib",
        "win32": "ricemath_graph_invariants_capi.dll",
    }.get(sys.platform, "libricemath_graph_invariants_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target" / "release" / filename
    override = os.environ.get("RICEMATH_GRAPH_INVARIANTS_LIB")
    module = _module_file()
    if override is not None:
        selected = override
    elif bundled.is_file():
        selected = str(bundled)
    elif fallback.is_file() or module is None:
        selected = str(fallback)
    else:
        selected = module
    try:
        return ct.CDLL(selected)
    except OSError as error:
        message = (
            f"RICEMATH_GRAPH_INVARIANTS_LIB={override!r}; wheel library: {bundled}; "
            f"repository library: {fallback}; pyo3 module file: {module}; tried: {selected}"
        )
        raise LibraryNotFoundError(message) from error


def _module_file() -> str | None:
    """Return the file of the pyo3 module, found without an import; it holds the C exports."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return None if spec is None or spec.origin is None else spec.origin


u32, u64, i64, i32 = ct.c_uint32, ct.c_uint64, ct.c_int64, ct.c_int32
size, f64, f32, char, string = ct.c_size_t, ct.c_double, ct.c_float, ct.c_char, ct.c_char_p
ptr = ct.POINTER


def _struct(name: str, fields: str, types: tuple) -> type[ct.Structure]:
    paired = tuple(zip(fields.split(), types, strict=True))
    return type(name, (ct.Structure,), {"__doc__": name, "_fields_": paired})


Graph = _struct("rm_graphinv_graph", "n adjacency", (u32, u32 * 32))
I128 = _struct("rm_graphinv_i128", "lo hi", (u64, i64))
U128 = _struct("rm_graphinv_u128", "lo hi", (u64, u64))
Poly = _struct("rm_graphinv_poly", "degree coefficients", (u32, I128 * 33))
Tutte = _struct("rm_graphinv_tutte", "x_degree y_degree coefficients", (u32, u32, u64 * 625))
Detail = _struct(
    "rm_graphinv_error_detail",
    "code set expected found index expected_value found_value field reason",
    (i32, u32, u64, u64, u64, f64, f64, char * 32, char * 128),
)


_CONSTRUCTORS = """empty:n path:n cycle:n complete:n star:n wheel:n hypercube:d
complete_bipartite:a,b grid:r,c petersen: from_edges:n,edges"""
CONSTRUCTORS: dict[str, str] = dict(item.split(":") for item in _CONSTRUCTORS.split())  # type: ignore[misc]
INTEGERS = {}
for _names, _parameter, _type in (
    ("chromatic_number independence_number clique_number component_count", "g", size),
    ("diameter radius girth", "g", size),
    ("triangle_count wiener_index", "g", u64),
    ("perfect_matching_count spanning_tree_count", "g", U128),
    ("labeled_graph_count connected_labeled_graph_count", "n", U128),
    ("labeled_tree_count unlabeled_graph_count unlabeled_tree_count", "n", U128),
    ("matching_number edge_cover_number vertex_cover_number chromatic_index odd_girth", "g", size),
    ("domination_number independent_domination_number", "g", size),
    ("degree_distance gutman_index hyper_wiener_index", "g", u64),
    ("acyclic_orientation_count hosoya_index", "g", U128),
    ("labeled_bicoloured_graph_count labeled_even_graph_count labeled_forest_count", "n", U128),
    ("labeled_rooted_tree_count unlabeled_connected_graph_count", "n", U128),
    ("unlabeled_forest_count unlabeled_rooted_tree_count", "n", U128),
):
    INTEGERS.update(dict.fromkeys(_names.split(), (_parameter, _type)))
LIB = load()
_TYPES = {"z": size, "g": ptr(Graph), "e": ptr(size)}
_PROTOTYPES = [
    ("graph_" + name, "z" * len(params.split(",")) if params else "", Graph)
    for name, params in CONSTRUCTORS.items()
]
_PROTOTYPES[-1] = ("graph_from_edges", "zez", Graph)
_PROTOTYPES += [(name, "g" if arg == "g" else "z", out) for name, (arg, out) in INTEGERS.items()]
_POLYS = "characteristic laplacian_characteristic chromatic matching independence clique"
_PROTOTYPES += [(name + "_polynomial", "g", Poly) for name in _POLYS.split()]
_PROTOTYPES += [("tutte_polynomial", "g", Tutte)]
_MORE = "distance_characteristic domination flow reliability seidel_characteristic"
_PROTOTYPES += [(name + "_polynomial", "g", Poly) for name in _MORE.split()]
_PROTOTYPES += [("signless_laplacian_characteristic_polynomial", "g", Poly)]
_PROTOTYPES += [("line_graph", "g", Graph), ("is_bipartite", "g", i32)]
_PROTOTYPES += [("center", "g", u32), ("periphery", "g", u32)]
_TABLE = [
    (name, [_TYPES[p] for p in args] + [ptr(out), ptr(Detail)], i32)
    for name, args, out in _PROTOTYPES
]
# Functions of a graph and a second integer; `k` is a uint32 and `v` a size_t.
WITH_INTEGER = {
    "walk_count": ("k", U128),
    "closed_walk_count": ("k", U128),
    "proper_colouring_count": ("k", U128),
    "eccentricity": ("v", size),
}
_TABLE += [
    (name, [ptr(Graph), u32 if arg == "k" else size, ptr(out), ptr(Detail)], i32)
    for name, (arg, out) in WITH_INTEGER.items()
]
_TABLE += [("maximum_matching", [ptr(Graph), ptr(size), size, ptr(size), ptr(Detail)], i32)]
_SPECTRA = "adjacency laplacian signless_laplacian normalized_laplacian"
for _name in _SPECTRA.split():
    for _suffix, _scalar in (("", f64), ("_f32", f32)):
        _args = [ptr(Graph), ptr(_scalar), size]
        _TABLE.append((_name + "_spectrum" + _suffix, [*_args, ptr(size), ptr(Detail)], i32))
_TABLE += [("error_kind", [i32], i32), ("error_kind_name", [i32], string), ("version", [], string)]
for _name, _args, _out in _TABLE:
    _function = getattr(LIB, "rm_graphinv_" + _name)
    for _attr, _value in (("argtypes", _args), ("restype", _out)):
        setattr(_function, _attr, _value)
