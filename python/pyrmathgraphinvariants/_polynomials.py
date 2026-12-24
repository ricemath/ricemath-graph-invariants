"""Table-driven polynomial and spectrum wrappers over the C library."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass

from . import _native as native
from ._errors import check
from ._functions import Graph, _graph


@dataclass(frozen=True)
class Tutte:
    """Coefficients of x^i y^j at coefficients[i][j], in ascending powers."""

    x_degree: int
    y_degree: int
    coefficients: tuple[tuple[int, ...], ...]


_POLYS = "characteristic laplacian_characteristic chromatic matching independence clique"
POLYNOMIALS = dict.fromkeys((name + "_polynomial" for name in _POLYS.split()), native.Poly)
_MORE = "distance_characteristic domination flow reliability seidel_characteristic"
_MORE += " signless_laplacian_characteristic"
POLYNOMIALS.update(dict.fromkeys((name + "_polynomial" for name in _MORE.split()), native.Poly))
POLYNOMIALS["tutte_polynomial"] = native.Tutte
_SPECTRA = "adjacency laplacian signless_laplacian normalized_laplacian"
SPECTRA = {
    name + "_spectrum" + suffix: scalar
    for name in _SPECTRA.split()
    for suffix, scalar in (("", native.f64), ("_f32", native.f32))
}


def _polynomial_factory(name: str, output: type) -> Callable:
    function = getattr(native.LIB, "rm_graphinv_" + name)

    def call(g: Graph) -> tuple[int, ...] | Tutte:
        result, detail = output(), native.Detail()
        check(function(ct.byref(_graph(g)), ct.byref(result), ct.byref(detail)), detail)
        if output is native.Poly:
            return tuple(c.hi << 64 | c.lo for c in result.coefficients[: result.degree + 1])
        return Tutte(
            result.x_degree,
            result.y_degree,
            tuple(
                tuple(result.coefficients[i * 25 + j] for j in range(result.y_degree + 1))
                for i in range(result.x_degree + 1)
            ),
        )

    call.__name__, call.__doc__ = name, f"Return {name.replace('_', ' ')} in ascending powers."
    return call


def _spectrum_factory(name: str, scalar: type[ct.c_double] | type[ct.c_float]) -> Callable:
    function = getattr(native.LIB, "rm_graphinv_" + name)

    def call(g: Graph) -> tuple[float, ...]:
        result, count, detail = (scalar * 32)(), native.size(), native.Detail()
        check(function(ct.byref(_graph(g)), result, 32, ct.byref(count), ct.byref(detail)), detail)
        return tuple(result[: count.value])

    doc = (
        f"Return {name.removesuffix('_f32')} with f32 precision."
        if name.endswith("_f32")
        else f"Return {name} in ascending order."
    )
    call.__name__, call.__doc__ = name, doc
    return call


for _name, _output in POLYNOMIALS.items():
    globals()[_name] = _polynomial_factory(_name, _output)
for _name, _scalar in SPECTRA.items():
    globals()[_name] = _spectrum_factory(_name, _scalar)
