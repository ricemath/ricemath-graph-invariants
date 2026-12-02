"""C ABI layouts and prototypes; no shared error state."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be loaded."""


def load() -> ct.CDLL:
    """Load the environment override, otherwise the repository release library."""
    filename = {
        "darwin": "libricemath_graph_invariants_capi.dylib",
        "win32": "ricemath_graph_invariants_capi.dll",
    }.get(sys.platform, "libricemath_graph_invariants_capi.so")
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    selected = os.environ.get("RICEMATH_GRAPH_INVARIANTS_LIB", str(fallback))
    try:
        return ct.CDLL(selected)
    except OSError as error:
        message = (
            f"Cannot load RICEMATH_GRAPH_INVARIANTS_LIB={selected!r}; "
            f"repository library: {fallback}"
        )
        raise LibraryNotFoundError(message) from error


def _struct(name: str, **fields: type) -> type[ct.Structure]:
    return type(name, (ct.Structure,), {"__doc__": name, "_fields_": tuple(fields.items())})


Graph = _struct("rm_graphinv_graph", n=ct.c_uint32, adjacency=ct.c_uint32 * 32)
I128 = _struct("rm_graphinv_i128", lo=ct.c_uint64, hi=ct.c_int64)
U128 = _struct("rm_graphinv_u128", lo=ct.c_uint64, hi=ct.c_uint64)
Poly = _struct("rm_graphinv_poly", degree=ct.c_uint32, coefficients=I128 * 33)
Tutte = _struct(
    "rm_graphinv_tutte", x_degree=ct.c_uint32, y_degree=ct.c_uint32, coefficients=ct.c_uint64 * 625
)
Detail = _struct(
    "rm_graphinv_error_detail",
    code=ct.c_int32,
    set=ct.c_uint32,
    expected=ct.c_uint64,
    found=ct.c_uint64,
    index=ct.c_uint64,
    expected_value=ct.c_double,
    found_value=ct.c_double,
    field=ct.c_char * 32,
    reason=ct.c_char * 128,
)


def _words(text: str) -> list[str]:
    return text.split()


CONSTRUCTORS = dict(
    item.split(":")
    for item in _words(
        "empty:n path:n cycle:n complete:n star:n wheel:n hypercube:d "
        "complete_bipartite:a,b grid:r,c petersen: from_edges:n,edges"
    )
)
INTEGERS = {}
for _names, _parameter, _type in (
    ("chromatic_number independence_number clique_number component_count", "g", ct.c_size_t),
    ("diameter radius girth", "g", ct.c_size_t),
    ("triangle_count wiener_index", "g", ct.c_uint64),
    ("perfect_matching_count spanning_tree_count", "g", U128),
    ("labeled_graph_count connected_labeled_graph_count", "n", U128),
    ("labeled_tree_count unlabeled_graph_count unlabeled_tree_count", "n", U128),
):
    INTEGERS.update(dict.fromkeys(_words(_names), (_parameter, _type)))
LIB = load()
_TYPES = {"z": ct.c_size_t, "g": ct.POINTER(Graph), "e": ct.POINTER(ct.c_size_t)}
_PROTOTYPES = [
    ("graph_" + name, "z" * len(params.split(",")) if params else "", Graph)
    for name, params in CONSTRUCTORS.items()
]
_PROTOTYPES[-1] = ("graph_from_edges", "zez", Graph)
_PROTOTYPES += [(name, "g" if arg == "g" else "z", out) for name, (arg, out) in INTEGERS.items()]
_POLYNOMIALS = _words(
    "characteristic laplacian_characteristic chromatic matching independence clique"
)
_PROTOTYPES += [(name + "_polynomial", "g", Poly) for name in _POLYNOMIALS]
_PROTOTYPES += [("tutte_polynomial", "g", Tutte)]
_TABLE = [
    (name, [_TYPES[p] for p in args] + [ct.POINTER(out), ct.POINTER(Detail)], ct.c_int32)
    for name, args, out in _PROTOTYPES
]
for _name in _words("adjacency laplacian signless_laplacian normalized_laplacian"):
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        _args = [ct.POINTER(Graph), ct.POINTER(_scalar), ct.c_size_t]
        _TABLE.append(
            (
                _name + "_spectrum" + _suffix,
                [*_args, ct.POINTER(ct.c_size_t), ct.POINTER(Detail)],
                ct.c_int32,
            )
        )
_TABLE += [
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
]
for _name, _args, _out in _TABLE:
    _function = getattr(LIB, "rm_graphinv_" + _name)
    _function.argtypes, _function.restype = _args, _out
