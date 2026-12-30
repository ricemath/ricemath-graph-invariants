"""Given the reference rows of tests/data/, when the added functions run, then results agree."""

from pathlib import Path

import pyrmathgraphinvariants as gi
import pytest

DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
GRAPH_ARG = {
    "walk_count": "k",
    "closed_walk_count": "k",
    "proper_colouring_count": "k",
    "eccentricity": "v",
}
ORDER_ONLY = {
    "labeled_bicoloured_graph_count",
    "labeled_even_graph_count",
    "labeled_forest_count",
    "labeled_rooted_tree_count",
    "unlabeled_connected_graph_count",
    "unlabeled_forest_count",
    "unlabeled_rooted_tree_count",
}
POLYNOMIALS = {
    "distance_characteristic_polynomial",
    "domination_polynomial",
    "flow_polynomial",
    "reliability_polynomial",
    "seidel_characteristic_polynomial",
    "signless_laplacian_characteristic_polynomial",
}
SCALARS = {
    "acyclic_orientation_count",
    "chromatic_index",
    "degree_distance",
    "domination_number",
    "edge_cover_number",
    "gutman_index",
    "hosoya_index",
    "hyper_wiener_index",
    "independent_domination_number",
    "matching_number",
    "odd_girth",
    "vertex_cover_number",
}


def parse_graph(text: str) -> gi.Graph:
    """Read `n:u-v,u-v` into a graph."""
    order, _, edges = text.partition(":")
    pairs = [tuple(map(int, e.split("-"))) for e in edges.split(",") if e not in ("", "-")]
    return gi.from_edges(int(order), pairs)


def rows() -> list[tuple[str, ...]]:
    """Return the rows of the functions that this package offers."""
    out = []
    wanted = ORDER_ONLY | POLYNOMIALS | SCALARS | set(GRAPH_ARG)
    wanted |= {"line_graph", "is_bipartite", "center", "periphery", "maximum_matching"}
    for path in sorted(DATA.glob("*.tsv")):
        for line in path.read_text().splitlines():
            fields = line.split("\t")
            if not line.startswith("#") and len(fields) >= 7 and fields[0] in wanted:
                out.append(tuple(fields))
    return out


def expected(name: str, value: str) -> object:
    """Convert the oracle value of a row to the Python result."""
    if name in POLYNOMIALS:
        return tuple(int(c) for c in value.split(","))
    if name == "line_graph":
        return parse_graph(value)
    if name == "is_bipartite":
        return value == "1"
    if name in ("center", "periphery"):
        return tuple(v for v in range(32) if int(value) >> v & 1)
    return int(value)


def call(name: str, graph: str, ints: str) -> object:
    """Call the function as the row names it."""
    if name in ORDER_ONLY:
        return getattr(gi, name)(int(ints))
    if name in GRAPH_ARG:
        return getattr(gi, name)(parse_graph(graph), int(ints))
    result = getattr(gi, name)(parse_graph(graph))
    return len(result) if name == "maximum_matching" else result


@pytest.mark.parametrize("row", rows(), ids=lambda r: f"{r[0]}-{r[1]}")
def test_reference_row(row: tuple[str, ...]) -> None:
    """Given a reference row, when called, then the value or the error class agrees."""
    name, _case, graph, ints, error, oracle = row[:6]
    if error != "-":
        kind, _, field = error.partition(":")
        cls = gi.NoValueError if kind == "NoValue" else gi.InvalidInputError
        with pytest.raises(cls) as raised:
            call(name, graph, ints)
        assert not field or raised.value.field == field
        return
    assert call(name, graph, ints) == expected(name, oracle)


def test_maximum_matching_pairs() -> None:
    """Given a path, when matched, then the pairs are disjoint edges of the graph."""
    g = gi.path(5)
    pairs = gi.maximum_matching(g)
    assert len(pairs) == gi.matching_number(g) == 2
    assert len({v for pair in pairs for v in pair}) == 4
    assert all(g.adjacency[u] >> v & 1 for u, v in pairs)


def test_invalid_inputs() -> None:
    """Given a bad integer or a bad graph, when called, then the error class is raised."""
    with pytest.raises(OverflowError):
        gi.walk_count(gi.path(3), 2**32)
    with pytest.raises(OverflowError):
        gi.eccentricity(gi.path(3), -1)
    with pytest.raises(gi.InvalidInputError):
        gi.is_bipartite(gi.Graph(33, (0,) * 32))
