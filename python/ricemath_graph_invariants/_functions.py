"""Value graphs and table-driven constructors and exact integer functions."""

from __future__ import annotations

import ctypes as ct
import inspect
from dataclasses import dataclass
from typing import TYPE_CHECKING

from . import _native as native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


@dataclass(frozen=True)
class Graph:
    """Simple undirected graph represented by 32 adjacency words, validated by C."""

    n: int
    adjacency: tuple[int, ...]


def _size(value: int) -> int:
    if not isinstance(value, int) or not 0 <= value <= ct.c_size_t(-1).value:
        message = "integer must fit size_t"
        raise OverflowError(message)
    return value


def _graph(value: Graph) -> native.Graph:
    if len(value.adjacency) != 32 or any(not 0 <= v < 2**32 for v in (value.n, *value.adjacency)):
        message = "graph requires a uint32 order and 32 uint32 adjacency words"
        raise ValueError(message)
    return native.Graph(value.n, (ct.c_uint32 * 32)(*value.adjacency))


def _factory(name: str, parameters: str, output: type, *, constructor: bool) -> Callable:
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD)
            for p in parameters.split(",")
            if p
        ]
    )
    function = getattr(native.LIB, "rm_graphinv_" + ("graph_" if constructor else "") + name)

    def call(
        *args: int | Graph | Sequence[tuple[int, int]],
        **kwargs: int | Graph | Sequence[tuple[int, int]],
    ) -> Graph | int:
        values = list(signature.bind(*args, **kwargs).arguments.values())
        if parameters == "g":
            values = [ct.byref(_graph(values[0]))]
        elif name == "from_edges":
            n, edges = values
            flat = [_size(v) for edge in edges for v in edge]
            if any(len(edge) != 2 for edge in edges):
                message = "each edge must have two endpoints"
                raise ValueError(message)
            values = [_size(n), (ct.c_size_t * max(1, len(flat)))(*flat), len(edges)]
        else:
            values = [_size(v) for v in values]
        result, detail = output(), native.Detail()
        check(function(*values, ct.byref(result), ct.byref(detail)), detail)
        if constructor:
            return Graph(result.n, tuple(result.adjacency))
        return (result.hi << 64 | result.lo) if output is native.U128 else result.value

    call.__name__, call.__doc__ = name, f"Return {name.replace('_', ' ')} through the C library."
    call.__signature__ = signature
    return call


for _name, _parameters in native.CONSTRUCTORS.items():
    globals()[_name] = _factory(_name, _parameters, native.Graph, constructor=True)
for _name, (_parameter, _output) in native.INTEGERS.items():
    globals()[_name] = _factory(_name, _parameter, _output, constructor=False)
