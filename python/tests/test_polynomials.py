"""Given graph inputs, when wrapped, then polynomial and spectrum values match Rust."""

import ricemath_graph_invariants as gi


def test_forest_identity() -> None:
    """Given a path, when polynomials are evaluated, then matching equals characteristic."""
    g = gi.path(5)
    assert gi.matching_polynomial(g) == gi.characteristic_polynomial(g)
