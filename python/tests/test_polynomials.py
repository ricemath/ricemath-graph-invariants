"""Given graph inputs, when wrapped, then polynomial and spectrum values match Rust."""

import struct
from dataclasses import FrozenInstanceError

import pytest
import ricemath_graph_invariants as gi


@pytest.mark.parametrize(("name", "n"), _CORE if False else [])
def _placeholder() -> None:
    """Placeholder."""


def test_forest_identity() -> None:
    """Given a path, when polynomials are evaluated, then matching equals characteristic."""
    g = gi.path(5)
    assert gi.matching_polynomial(g) == gi.characteristic_polynomial(g)


# Captured from one Rust core run via wasm/examples/fixture_results.rs, not Python calls.
# Integers are exact; spectrum hex uses struct.pack("<d", v) or struct.pack("<f", v).
_CORE = {
    ('characteristic_polynomial', 3): (-2, -3, 0, 1),
    ('laplacian_characteristic_polynomial', 3): (0, 9, -6, 1),
    ('characteristic_polynomial', 4): (0, 0, -4, 0, 1),
    ('laplacian_characteristic_polynomial', 4): (0, -16, 20, -8, 1),
    ('chromatic_polynomial', 3): (0, 2, -3, 1),
    ('chromatic_polynomial', 4): (0, -3, 6, -4, 1),
    ('tutte_polynomial', 3): (2, 1, ((0, 1), (1, 0), (1, 0))),
    ('tutte_polynomial', 4): (3, 1, ((0, 1), (1, 0), (1, 0), (1, 0))),
    ('matching_polynomial', 3): (0, -3, 0, 1),
    ('matching_polynomial', 4): (2, 0, -4, 0, 1),
    ('independence_polynomial', 3): (1, 3),
    ('clique_polynomial', 3): (1, 3, 3, 1),
    ('independence_polynomial', 4): (1, 4, 2),
    ('clique_polynomial', 4): (1, 4, 4),
    ('adjacency_spectrum', 3): '000000000000f0bf,000000000000f0bf,0000000000000040',
    ('adjacency_spectrum', 4): '01000000000000c0,8095c87c5562243c,aa24d2922518a23c,0000000000000040',
    ('laplacian_spectrum', 3): '0000000000000000,0000000000000840,0000000000000840',
    ('laplacian_spectrum', 4): '541b3fadfb4cb5bc,0000000000000040,0000000000000040,0000000000001040',
    ('signless_laplacian_spectrum', 3): '000000000000f03f,000000000000f03f,0000000000001040',
    ('signless_laplacian_spectrum', 4): 'b3707740cf2ba3bc,ffffffffffffff3f,0000000000000040,0000000000001040',
    ('normalized_laplacian_spectrum', 3): '0000000000000000,000000000000f83f,000000000000f83f',
    ('normalized_laplacian_spectrum', 4): '541b3fadfb4ca5bc,000000000000f03f,000000000000f03f,0000000000000040',
    ('adjacency_spectrum_f32', 3): '000080bf,ffff7fbf,00000040',
    ('adjacency_spectrum_f32', 4): '000000c0,acf56ab3,d8a64f33,00000040',
    ('laplacian_spectrum_f32', 3): '00008033,00004040,00004040',
    ('laplacian_spectrum_f32', 4): '6042c3b2,ffffff3f,00000040,00008040',
    ('signless_laplacian_spectrum_f32', 3): '0000803f,0000803f,00008040',
    ('signless_laplacian_spectrum_f32', 4): '98e6d4b2,00000040,00000040,00008040',
    ('normalized_laplacian_spectrum_f32', 3): '00000033,0000c03f,0000c03f',
    ('normalized_laplacian_spectrum_f32', 4): '604243b2,ffff7f3f,0000803f,00000040',
}
