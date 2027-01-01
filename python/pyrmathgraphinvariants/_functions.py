"""Value graphs and table-driven constructors and exact integer functions."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from inspect import Parameter, Signature

from . import _native as native
from ._errors import check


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


def _graph(value: Graph) -> ct.Structure:
    if len(value.adjacency) != 32 or any(not 0 <= v < 2**32 for v in (value.n, *value.adjacency)):
        message = "graph requires a uint32 order and 32 uint32 adjacency words"
        raise ValueError(message)
    return native.Graph(value.n, (ct.c_uint32 * 32)(*value.adjacency))


def _factory(name: str, parameters: str, output: type, *, constructor: bool) -> Callable:
    names = [p for p in parameters.split(",") if p]
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in names])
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
            edges = tuple(edges)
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
    vars(call).update(__signature__=signature)  # read by inspect.signature, not by attribute access
    return call


for _name, _parameters in native.CONSTRUCTORS.items():
    globals()[_name] = _factory(_name, _parameters, native.Graph, constructor=True)
for _name, (_parameter, _output) in native.INTEGERS.items():
    globals()[_name] = _factory(_name, _parameter, _output, constructor=False)


def _run(function: Callable, args: list, output: ct.Structure | ct.c_uint32 | ct.c_int32) -> object:
    detail = native.Detail()
    check(function(*args, ct.byref(output), ct.byref(detail)), detail)
    return output


def _unsigned(value: int, field: str, limit: int) -> int:
    if not isinstance(value, int) or not 0 <= value <= limit:
        message = f"{field} must be an integer in 0..{limit}"
        raise OverflowError(message)
    return value


def _with_integer(name: str, argument: str, output: type) -> Callable:
    function = getattr(native.LIB, "rm_graphinv_" + name)
    limit = 2**32 - 1 if argument == "k" else ct.c_size_t(-1).value

    def run(g: Graph, k: int) -> int:
        value = _unsigned(k, argument, limit)
        if argument == "v":
            value = _size(k)
        result = _run(function, [ct.byref(_graph(g)), value], output())
        return result.hi << 64 | result.lo if output is native.U128 else result.value  # type: ignore[attr-defined]

    signature = Signature(
        [
            Parameter("g", Parameter.POSITIONAL_OR_KEYWORD, annotation=Graph),
            Parameter(argument, Parameter.POSITIONAL_OR_KEYWORD, annotation=int),
        ],
        return_annotation=int,
    )

    def call(*args: Graph | int, **kwargs: Graph | int) -> int:
        g, k = signature.bind(*args, **kwargs).args
        return run(g, k)

    vars(call).update(__signature__=signature)
    call.__name__ = call.__qualname__ = name
    call.__doc__ = f"Return {name.replace('_', ' ')} of a graph and the integer `{argument}`."
    return call


for _name, (_argument, _output) in native.WITH_INTEGER.items():
    globals()[_name] = _with_integer(_name, _argument, _output)


def line_graph(g: Graph) -> Graph:
    """Return the line graph; vertices are the edges of `g` in lexicographic order."""
    result = _run(native.LIB.rm_graphinv_line_graph, [ct.byref(_graph(g))], native.Graph())
    return Graph(result.n, tuple(result.adjacency))  # type: ignore[attr-defined]


def is_bipartite(g: Graph) -> bool:
    """Return whether the graph has no odd cycle."""
    function = native.LIB.rm_graphinv_is_bipartite
    return bool(_run(function, [ct.byref(_graph(g))], ct.c_int32()).value)  # type: ignore[attr-defined]


def _vertex_set(name: str) -> Callable:
    function = getattr(native.LIB, "rm_graphinv_" + name)

    def call(g: Graph) -> tuple[int, ...]:
        mask = _run(function, [ct.byref(_graph(g))], ct.c_uint32()).value  # type: ignore[attr-defined]
        return tuple(v for v in range(32) if mask >> v & 1)

    call.__name__, call.__doc__ = name, f"Return the {name} vertices in ascending order."
    return call


center = _vertex_set("center")
periphery = _vertex_set("periphery")


def maximum_matching(g: Graph) -> tuple[tuple[int, int], ...]:
    """Return the edges of one maximum matching as (u, v) pairs."""
    out, count, detail = (native.size * 32)(), native.size(), native.Detail()
    function = native.LIB.rm_graphinv_maximum_matching
    check(function(ct.byref(_graph(g)), out, 16, ct.byref(count), ct.byref(detail)), detail)
    return tuple((out[2 * i], out[2 * i + 1]) for i in range(count.value))
