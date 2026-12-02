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


# Expected values copied from one Rust core run (not Python binding calls).
@pytest.mark.parametrize(
    ("name", "args", "n", "words"),
    [
        ("empty", (3,), 3, ()),
        ("empty", (4,), 4, ()),
        ("path", (3,), 3, (2, 5, 2)),
        ("path", (4,), 4, (2, 5, 10, 4)),
        ("cycle", (3,), 3, (6, 5, 3)),
        ("cycle", (4,), 4, (10, 5, 10, 5)),
        ("complete", (3,), 3, (6, 5, 3)),
        ("complete", (4,), 4, (14, 13, 11, 7)),
        ("star", (3,), 3, (6, 1, 1)),
        ("star", (4,), 4, (14, 1, 1, 1)),
        ("wheel", (4,), 4, (14, 13, 11, 7)),
        ("wheel", (5,), 5, (30, 21, 11, 21, 11)),
        ("hypercube", (1,), 2, (2, 1)),
        ("hypercube", (2,), 4, (6, 9, 9, 6)),
        ("complete_bipartite", (1, 2), 3, (6, 1, 1)),
        ("complete_bipartite", (2, 2), 4, (12, 12, 3, 3)),
        ("grid", (1, 3), 3, (2, 5, 2)),
        ("grid", (2, 2), 4, (6, 9, 9, 6)),
        ("petersen", (), 10, (50, 69, 138, 276, 521, 385, 770, 548, 104, 208)),
        ("petersen", (), 10, (50, 69, 138, 276, 521, 385, 770, 548, 104, 208)),
        ("from_edges", (3, [(0, 1)]), 3, (2, 1)),
        ("from_edges", (4, [(1, 2)]), 4, (0, 4, 2)),
    ],
)
def test_constructors(name: str, args: tuple, n: int, words: tuple[int, ...]) -> None:
    """Given two core inputs, when constructed, then all adjacency words agree."""
    assert getattr(gi, name)(*args) == gi.Graph(n, words + (0,) * (32 - len(words)))


@pytest.mark.parametrize(
    ("name", "first", "second"),
    [
        ("chromatic_number", 3, 2),
        ("independence_number", 1, 2),
        ("clique_number", 3, 2),
        ("component_count", 1, 1),
        ("diameter", 1, 2),
        ("radius", 1, 2),
        ("girth", 3, 4),
        ("triangle_count", 1, 0),
        ("wiener_index", 3, 8),
        ("perfect_matching_count", 0, 2),
        ("spanning_tree_count", 3, 4),
        ("labeled_graph_count", 8, 64),
        ("connected_labeled_graph_count", 4, 38),
        ("labeled_tree_count", 3, 16),
        ("unlabeled_graph_count", 4, 11),
        ("unlabeled_tree_count", 1, 2),
    ],
)
def test_integers(name: str, first: int, second: int) -> None:
    """Given two core inputs, when evaluated, then exact Python integers agree."""
    for n, expected in ((3, first), (4, second)):
        result = getattr(gi, name)(
            n
            if name.endswith("graph_count")
            or name.endswith("tree_count")
            and name != "spanning_tree_count"
            else gi.cycle(n)
        )
        assert type(result) is int
        assert result == expected
