"""Given native results, when Python calls the ABI, then values and errors agree."""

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
    with pytest.raises(gi.NoValueError) as error:
        gi.diameter(gi.empty(0))
    assert (error.value.code, error.value.kind_name, error.value.reason) == (
        2,
        "no_value",
        "the graph has no vertices",
    )
    assert error.value.position is None
    for call, field in (
        (lambda: gi.labeled_graph_count(17), "n"),
        (lambda: gi.chromatic_number(gi.Graph(33, (0,) * 32)), "g"),
    ):
        with pytest.raises(gi.InvalidInputError) as invalid:
            call()
        assert (invalid.value.code, invalid.value.kind, invalid.value.field) == (257, 1, field)
        assert invalid.value.position == 0
        assert all(
            getattr(invalid.value, name) is None
            for name in ("expected", "found", "index", "expected_value", "found_value")
        )
