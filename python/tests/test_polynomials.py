"""Given graph inputs, when wrapped, then polynomial and spectrum values match Rust."""

import inspect
import struct
from dataclasses import FrozenInstanceError

import pytest
import ricemath_graph_invariants as gi


def test_forest_identity() -> None:
    """Given a path, when polynomials are evaluated, then matching equals characteristic."""
    g = gi.path(5)
    assert gi.matching_polynomial(g) == gi.characteristic_polynomial(g)


# Captured from one Rust core run via wasm/examples/fixture_results.rs, not Python calls.
# Integers are exact; spectrum hex uses struct.pack("<d", v) or struct.pack("<f", v).
_CORE = {
    ("characteristic_polynomial", 3): (-2, -3, 0, 1),
    ("laplacian_characteristic_polynomial", 3): (0, 9, -6, 1),
    ("characteristic_polynomial", 4): (0, 0, -4, 0, 1),
    ("laplacian_characteristic_polynomial", 4): (0, -16, 20, -8, 1),
    ("chromatic_polynomial", 3): (0, 2, -3, 1),
    ("chromatic_polynomial", 4): (0, -3, 6, -4, 1),
    ("tutte_polynomial", 3): (2, 1, ((0, 1), (1, 0), (1, 0))),
    ("tutte_polynomial", 4): (3, 1, ((0, 1), (1, 0), (1, 0), (1, 0))),
    ("matching_polynomial", 3): (0, -3, 0, 1),
    ("matching_polynomial", 4): (2, 0, -4, 0, 1),
    ("independence_polynomial", 3): (1, 3),
    ("clique_polynomial", 3): (1, 3, 3, 1),
    ("independence_polynomial", 4): (1, 4, 2),
    ("clique_polynomial", 4): (1, 4, 4),
    ("adjacency_spectrum", 3): "000000000000f0bf,000000000000f0bf,0000000000000040",
    (
        "adjacency_spectrum",
        4,
    ): "01000000000000c0,8095c87c5562243c,aa24d2922518a23c,0000000000000040",
    ("laplacian_spectrum", 3): "0000000000000000,0000000000000840,0000000000000840",
    (
        "laplacian_spectrum",
        4,
    ): "541b3fadfb4cb5bc,0000000000000040,0000000000000040,0000000000001040",
    ("signless_laplacian_spectrum", 3): "000000000000f03f,000000000000f03f,0000000000001040",
    (
        "signless_laplacian_spectrum",
        4,
    ): "b3707740cf2ba3bc,ffffffffffffff3f,0000000000000040,0000000000001040",
    ("normalized_laplacian_spectrum", 3): "0000000000000000,000000000000f83f,000000000000f83f",
    (
        "normalized_laplacian_spectrum",
        4,
    ): "541b3fadfb4ca5bc,000000000000f03f,000000000000f03f,0000000000000040",
    ("adjacency_spectrum_f32", 3): "000080bf,ffff7fbf,00000040",
    ("adjacency_spectrum_f32", 4): "000000c0,acf56ab3,d8a64f33,00000040",
    ("laplacian_spectrum_f32", 3): "00008033,00004040,00004040",
    ("laplacian_spectrum_f32", 4): "6042c3b2,ffffff3f,00000040,00008040",
    ("signless_laplacian_spectrum_f32", 3): "0000803f,0000803f,00008040",
    ("signless_laplacian_spectrum_f32", 4): "98e6d4b2,00000040,00000040,00008040",
    ("normalized_laplacian_spectrum_f32", 3): "00000033,0000c03f,0000c03f",
    ("normalized_laplacian_spectrum_f32", 4): "604243b2,ffff7f3f,0000803f,00000040",
}


@pytest.mark.parametrize(("name", "n"), _CORE)
def test_function_contract(name: str, n: int) -> None:
    """Given each wrapper and input, when inspected, then its name and parameter agree."""
    function = getattr(gi, name)
    assert function.__name__ == name
    assert list(inspect.signature(function).parameters) == ["g"]
    assert function(g=gi.cycle(n)) == function(gi.cycle(n))


@pytest.mark.parametrize(
    ("name", "n"),
    [(name, n) for name, n in _CORE if name.endswith("_polynomial") and name != "tutte_polynomial"],
)
def test_polynomial_core_values(name: str, n: int) -> None:
    """Given two Rust inputs per polynomial, when wrapped, then integer values agree."""
    result = getattr(gi, name)(gi.cycle(n))
    assert type(result) is tuple
    assert all(type(v) is int for v in result)
    assert result == _CORE[name, n]


@pytest.mark.parametrize("n", [3, 4])
def test_tutte_core_values(n: int) -> None:
    """Given two Rust inputs, when Tutte is wrapped, then degrees and coefficients agree."""
    assert gi.tutte_polynomial(gi.cycle(n)) == gi.Tutte(*_CORE["tutte_polynomial", n])


@pytest.mark.parametrize(("name", "n"), [(name, n) for name, n in _CORE if "spectrum" in name])
def test_spectrum_core_values(name: str, n: int) -> None:
    """Given two Rust inputs per spectrum, when wrapped, then sorted values agree by bits."""
    result = getattr(gi, name)(gi.cycle(n))
    fmt = "<f" if name.endswith("_f32") else "<d"
    assert type(result) is tuple
    assert all(type(v) is float for v in result)
    assert list(result) == sorted(result)
    assert ",".join(struct.pack(fmt, v).hex() for v in result) == _CORE[name, n]


def test_petersen_example() -> None:
    """Given Petersen, when formatted as the C example, then documented lines agree."""
    g = gi.petersen()
    assert " ".join(map(str, gi.chromatic_polynomial(g))) == (
        "0 -704 2606 -4305 4275 -2861 1353 -455 105 -15 1"
    )
    assert sum(map(sum, gi.tutte_polynomial(g).coefficients)) == 2000
    assert " ".join(f"{v:.15g}" for v in gi.adjacency_spectrum(g)) == (
        "-2 -2 -2 -2 0.999999999999999 1 1 1 1 3"
    )
    assert " ".join(f"{v:.6g}" for v in gi.adjacency_spectrum_f32(g)) == (
        "-2 -2 -2 -2 0.999999 1 1 1 1 3"
    )


def test_polynomial_errors() -> None:
    """Given excessive edges or coefficient overflow, when called, then errors retain detail."""
    with pytest.raises(gi.InvalidInputError) as invalid:
        gi.tutte_polynomial(gi.complete(8))
    assert (invalid.value.code, invalid.value.field) == (257, "g")
    with pytest.raises(gi.NoValueError) as overflow:
        gi.laplacian_characteristic_polynomial(gi.complete(32))
    assert overflow.value.code == 2
    assert gi.chromatic_polynomial(gi.empty(0)) == (1,)


_SPECTRA = [name for name, n in _CORE if "spectrum" in name and n == 3]


@pytest.mark.parametrize("name", _SPECTRA)
def test_spectrum_limits(name: str) -> None:
    """Given zero, 32 or 33 vertices, when called, then counts and error details agree."""
    function = getattr(gi, name)
    assert function(gi.empty(0)) == ()
    zeros = function(gi.empty(32))
    assert len(zeros) == 32
    assert all(v.hex() == "0x0.0p+0" for v in zeros)
    with pytest.raises(gi.InvalidInputError) as invalid:
        function(gi.Graph(33, (0,) * 32))
    assert (invalid.value.code, invalid.value.field) == (257, "g")
    if name.endswith("_f32"):
        assert name.removesuffix("_f32") in function.__doc__


def test_tutte_value() -> None:
    """Given a Tutte result, when inspected or changed, then its nested value is immutable."""
    result = gi.tutte_polynomial(gi.empty(0))
    assert result == gi.Tutte(0, 0, ((1,),))
    assert list(inspect.signature(gi.Tutte).parameters) == [
        "x_degree",
        "y_degree",
        "coefficients",
    ]
    for field in ("x_degree", "y_degree", "coefficients"):
        with pytest.raises(FrozenInstanceError):
            setattr(result, field, 1)
