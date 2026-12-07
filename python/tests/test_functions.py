"""Given native results, when Python calls the ABI, then values and errors agree."""

import ast

import pytest
import ricemath_graph_invariants as gi


def test_examples() -> None:
    """Given the C example, when wrapped, then its exact results agree."""
    edges = [
        (u, v)
        for i in range(5)
        for u, v in ((i, (i + 1) % 5), (i, i + 5), (i + 5, 5 + (i + 2) % 5))
    ]
    assert gi.from_edges(10, edges) == gi.petersen()
    assert gi.path(4).adjacency == (2, 5, 10, 4) + (0,) * 28
    assert gi.from_edges(0, []) == gi.empty(0)
    assert gi.spanning_tree_count(gi.petersen()) == 2000
    assert gi.chromatic_number(gi.petersen()) == 3
    assert gi.labeled_tree_count(10) == 100000000
    assert gi.labeled_graph_count(16) == 2**120


def test_errors() -> None:
    """Given invalid inputs, when called, then only that call's detail is returned."""
    for call, kind, code, field in (
        (lambda: gi.diameter(gi.empty(0)), gi.NoValueError, 2, ""),
        (lambda: gi.labeled_graph_count(17), gi.InvalidInputError, 257, "n"),
        (lambda: gi.chromatic_number(gi.Graph(33, (0,) * 32)), gi.InvalidInputError, 257, "g"),
    ):
        with pytest.raises(kind) as error:
            call()
        detail = error.value
        assert (detail.code, detail.kind, detail.field) == (code, code & 255, field)
        assert detail.position == (0 if field else None)
        if not field:
            assert (detail.kind_name, detail.reason) == ("no_value", "the graph has no vertices")
        assert all(
            getattr(detail, name) is None
            for name in ("expected", "found", "index", "expected_value", "found_value")
        )


# Expected values copied from one Rust core run (not Python binding calls).
_CONSTRUCTORS = """empty|[((3,),3,()),((4,),4,())] path|[((3,),3,(2,5,2)),((4,),4,(2,5,10,4))]
cycle|[((3,),3,(6,5,3)),((4,),4,(10,5,10,5))] complete|[((3,),3,(6,5,3)),((4,),4,(14,13,11,7))]
star|[((3,),3,(6,1,1)),((4,),4,(14,1,1,1))] wheel|[((4,),4,(14,13,11,7)),((5,),5,(30,21,11,21,11))]
hypercube|[((1,),2,(2,1)),((2,),4,(6,9,9,6))]
complete_bipartite|[((1,2),3,(6,1,1)),((2,2),4,(12,12,3,3))]
grid|[((1,3),3,(2,5,2)),((2,2),4,(6,9,9,6))]
petersen|[((),10,(50,69,138,276,521,385,770,548,104,208))]
from_edges|[((3,[(0,1)]),3,(2,1)),((4,[(1,2)]),4,(0,4,2))]"""
_COUNTS = """chromatic_number:3,2 independence_number:1,2 clique_number:3,2 component_count:1,1
diameter:1,2 radius:1,2 girth:3,4 triangle_count:1,0 wiener_index:3,8 perfect_matching_count:0,2
spanning_tree_count:3,4 labeled_graph_count:8,64 connected_labeled_graph_count:4,38
labeled_tree_count:3,16 unlabeled_graph_count:4,11 unlabeled_tree_count:1,2"""


def test_core_values() -> None:
    """Given two core inputs per function, when wrapped, then exact values agree."""
    for row in _CONSTRUCTORS.split():
        name, cases = row.split("|")
        for args, n, words in ast.literal_eval(cases):
            assert getattr(gi, name)(*args) == gi.Graph(n, words + (0,) * (32 - len(words)))
    for row in _COUNTS.split():
        name, values = row.split(":")
        for n, expected in zip((3, 4), map(int, values.split(",")), strict=True):
            scalar = name.endswith(("graph_count", "tree_count")) and name != "spanning_tree_count"
            result = getattr(gi, name)(n if scalar else gi.cycle(n))
            assert type(result) is int
            assert result == expected


def test_boundary_kinds() -> None:
    """Given null, panic and unknown kinds, when raised, then each maps to its exception."""
    import ctypes as ct

    from ricemath_graph_invariants import _native as native
    from ricemath_graph_invariants._errors import check

    detail, out = native.Detail(), native.size()
    code = native.LIB.rm_graphinv_diameter(None, ct.byref(out), ct.byref(detail))
    assert code == 259
    with pytest.raises(gi.NullPointerError) as error:
        check(code, detail)
    assert (error.value.kind, error.value.kind_name, error.value.field) == (3, "null_pointer", "g")
    assert error.value.position == 0
    assert out.value == 0
    for injected, name in ((4, "panic"), (5, "unknown")):
        with pytest.raises(gi.GraphInvariantsError) as raised:
            check(injected, native.Detail())
        assert type(raised.value) is gi.GraphInvariantsError
        assert raised.value.kind == injected
        assert raised.value.position is None
        assert name in raised.value.kind_name


def test_injected_kinds_carry_detail() -> None:
    """Given injected kinds 4, 5 and 100 with a detail, when checked, then code and detail stay."""
    from ricemath_graph_invariants import _native as native
    from ricemath_graph_invariants._errors import check

    for kind, name in ((4, "panic"), (5, "unknown_error"), (100, "unknown")):
        for code in (kind, kind + 512):
            detail = native.Detail()
            detail.code, detail.reason = code, b"injected"
            with pytest.raises(gi.GraphInvariantsError) as raised:
                check(code, detail)
            error = raised.value
            assert type(error) is gi.GraphInvariantsError
            assert (error.code, error.kind, error.kind_name) == (code, kind, name)
            assert (error.field, error.reason) == ("", "injected")
            assert error.position == (None if code < 256 else 1)
            assert error.expected is None and error.found_value is None
