"""Given Rust fixture words, when Python replays them, then all bits and errors agree."""

import ctypes as ct
import os
import struct
from collections import Counter
from dataclasses import dataclass, replace
from itertools import chain
from pathlib import Path

import pyrmathgraphinvariants as gi
import pytest
from pyrmathgraphinvariants import _native as native
from pyrmathgraphinvariants._errors import GraphInvariantsError as CtypesError
from pyrmathgraphinvariants._errors import check

_MASK = (1 << 64) - 1
_RESULTS_ENV = "RICEMATH_GRAPH_INVARIANTS_RESULTS"


def _integer_words(value: int) -> tuple[int, ...]:
    return (value,)


def _wide_words(value: int) -> tuple[int, ...]:
    return value & _MASK, (value >> 64) & _MASK


def _polynomial_words(value: tuple[int, ...]) -> tuple[int, ...]:
    return (len(value) - 1, *(word for c in value for word in _wide_words(c)))


def _tutte_words(value: gi.Tutte) -> tuple[int, ...]:
    return (
        value.x_degree,
        value.y_degree,
        *chain.from_iterable(value.coefficients),
    )


def _spectrum_words(value: tuple[float, ...]) -> tuple[int, ...]:
    # The Rust stream widens f32 to f64 before taking bits.
    return tuple(struct.unpack("<Q", struct.pack("<d", v))[0] for v in value)


FUNCTIONS = {
    "adjacency_spectrum": (gi.adjacency_spectrum, _spectrum_words),
    "laplacian_spectrum": (gi.laplacian_spectrum, _spectrum_words),
    "signless_laplacian_spectrum": (gi.signless_laplacian_spectrum, _spectrum_words),
    "normalized_laplacian_spectrum": (
        gi.normalized_laplacian_spectrum,
        _spectrum_words,
    ),
    "characteristic_polynomial": (gi.characteristic_polynomial, _polynomial_words),
    "laplacian_characteristic_polynomial": (
        gi.laplacian_characteristic_polynomial,
        _polynomial_words,
    ),
    "chromatic_polynomial": (gi.chromatic_polynomial, _polynomial_words),
    "matching_polynomial": (gi.matching_polynomial, _polynomial_words),
    "independence_polynomial": (gi.independence_polynomial, _polynomial_words),
    "clique_polynomial": (gi.clique_polynomial, _polynomial_words),
    "tutte_polynomial": (gi.tutte_polynomial, _tutte_words),
    "chromatic_number": (gi.chromatic_number, _integer_words),
    "independence_number": (gi.independence_number, _integer_words),
    "clique_number": (gi.clique_number, _integer_words),
    "component_count": (gi.component_count, _integer_words),
    "diameter": (gi.diameter, _integer_words),
    "radius": (gi.radius, _integer_words),
    "girth": (gi.girth, _integer_words),
    "triangle_count": (gi.triangle_count, _integer_words),
    "wiener_index": (gi.wiener_index, _integer_words),
    "perfect_matching_count": (gi.perfect_matching_count, _wide_words),
    "spanning_tree_count": (gi.spanning_tree_count, _wide_words),
    "labeled_graph_count": (gi.labeled_graph_count, _wide_words),
    "connected_labeled_graph_count": (gi.connected_labeled_graph_count, _wide_words),
    "labeled_tree_count": (gi.labeled_tree_count, _wide_words),
    "unlabeled_graph_count": (gi.unlabeled_graph_count, _wide_words),
    "unlabeled_tree_count": (gi.unlabeled_tree_count, _wide_words),
}


@dataclass(frozen=True)
class FixtureRow:
    """One Rust reference call with decimal arguments and hexadecimal result words."""

    kind: str
    name: str
    row_id: str
    arguments: tuple[int, ...]
    code: int
    words: tuple[int, ...]
    field: str


def load_fixture_rows() -> tuple[list[FixtureRow], int]:
    """Read the required stream, rejecting missing input and malformed framing."""
    path = os.environ.get(_RESULTS_ENV)
    assert path, f"{_RESULTS_ENV} must name the Rust fixture_results.tsv"
    rows, end = [], None
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        assert end is None, "data after END"
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
            continue
        tag, kind, name, row_id, args, code, words, field = line.split("\t")
        assert tag == "R", f"invalid record tag: {tag}"
        assert kind in {"int", "f64", "f32"}, f"invalid fixture type: {kind}"
        rows.append(
            FixtureRow(
                kind,
                name,
                row_id,
                () if args == "-" else tuple(map(int, args.split(","))),
                int(code),
                () if words == "-" else tuple(int(word, 16) for word in words.split(",")),
                "" if field == "-" else field,
            )
        )
    assert end is not None, "missing END count"
    return rows, end


def _short_spectrum(row: FixtureRow, graph: gi.Graph) -> tuple[float, ...]:
    """Call the C prototype with the reference output length and a fresh detail."""
    scalar = native.f32 if row.kind == "f32" else native.f64
    suffix = "_f32" if row.kind == "f32" else ""
    function = getattr(native.LIB, "rm_graphinv_" + row.name + suffix)
    c_graph = native.Graph(graph.n, (native.u32 * 32)(*graph.adjacency))
    values, count, detail = (scalar * 32)(), native.size(), native.Detail()
    check(
        function(
            ct.byref(c_graph),
            values,
            row.arguments[33],
            ct.byref(count),
            ct.byref(detail),
        ),
        detail,
    )
    return tuple(values[: count.value])


def compare_row(row: FixtureRow) -> str | None:
    """Return one labeled difference, or None; safe to reuse from the thread replay."""
    function, encode = FUNCTIONS[row.name]
    code, field, words = 0, "", ()
    try:
        if len(row.arguments) == 1:
            value = function(row.arguments[0])
        else:
            graph = gi.Graph(row.arguments[0], row.arguments[1:33])
            if encode is _spectrum_words and row.arguments[33] < graph.n:
                value = _short_spectrum(row, graph)
            else:
                if row.kind == "f32":
                    function = getattr(gi, row.name + "_f32")
                value = function(graph)
        words = encode(value)
    # The short-spectrum rows call the C prototype (ctypes errors); the rest use the backend.
    except (gi.GraphInvariantsError, CtypesError) as error:
        code, field = error.code, error.field
    if code != row.code:
        difference = f"code {code}, expected {row.code}"
    elif code and field != row.field:
        difference = f"field {field!r}, expected {row.field!r}"
    elif not code and words != row.words:
        difference = f"words {words!r}, expected {row.words!r}"
    else:
        return None
    return f"{row.kind} {row.name} {row.row_id}: {difference}"


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed, then each result word, code and error field agrees."""
    rows, _ = load_fixture_rows()
    differences = [difference for row in rows if (difference := compare_row(row)) is not None]
    assert not differences, f"{len(differences)} replay differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then all 27 functions and 1327 rows are covered."""
    rows, end = load_fixture_rows()
    assert {row.name for row in rows} == FUNCTIONS.keys()
    assert len(FUNCTIONS) == 27
    assert len(rows) == end == 1327
    assert Counter(row.kind for row in rows) == {"int": 903, "f64": 212, "f32": 212}


def test_results_environment_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given no results variable, when loading, then failure names the required variable."""
    monkeypatch.delenv(_RESULTS_ENV, raising=False)
    with pytest.raises(AssertionError, match=_RESULTS_ENV):
        load_fixture_rows()


def test_comparison_rejects_differences() -> None:
    """Given changed expected bits or errors, when compared, then differences name the row."""
    rows, _ = load_fixture_rows()
    success = next(row for row in rows if row.kind == "f32" and row.words)
    failure = next(row for row in rows if row.code)
    changed = (
        replace(success, words=(success.words[0] ^ 1, *success.words[1:])),
        replace(failure, code=0),
        replace(failure, field=failure.field + "changed"),
    )
    for row in changed:
        difference = compare_row(row)
        assert difference is not None
        assert f"{row.kind} {row.name} {row.row_id}" in difference


_ROOT = Path(__file__).resolve().parents[2]
# The package __all__, read through vars() so a static checker accepts it.
_PUBLIC: list[str] = list(vars(gi)["__all__"])
_EXTENSION_MARK = "ctypes extension inventory: exposed:"


def _extension_names() -> set[str]:
    """Return the function column of every tests/data row: the 34 extension functions."""
    names = set()
    for path in sorted((_ROOT / "tests" / "data").glob("*.tsv")):
        if path.name == "plain_api.tsv":  # Rust call text, not replay rows
            continue
        for line in path.read_text(encoding="utf-8").splitlines():
            if line and not line.startswith("#"):
                names.add(line.split("\t", 1)[0])
    return names


def test_extension_functions_exposed() -> None:
    """Given the 34 extension rows, when compared with the package, then each is public."""
    extensions = _extension_names()
    assert len(extensions) == 34
    assert not extensions & FUNCTIONS.keys()
    assert not [n for n in extensions if not callable(getattr(gi, n, None))]
    assert extensions <= set(_PUBLIC)


def test_exposed_functions_all_replayed() -> None:
    """Given the ctypes inventory, when compared with FUNCTIONS, then each call is replayed.

    The 34 extension functions have no Rust fixture word stream; test_reference_data.py
    compares them with tests/data instead.
    """
    constructors = {
        "complete",
        "complete_bipartite",
        "cycle",
        "empty",
        "from_edges",
        "grid",
    }
    constructors |= {"hypercube", "path", "petersen", "star", "wheel"}
    names = {
        name.removesuffix("_f32")
        for name in _PUBLIC
        if callable(getattr(gi, name))
        and not isinstance(getattr(gi, name), type)
        and name not in constructors
    }
    assert names - _extension_names() == FUNCTIONS.keys()


def test_report_names_extensions_exposed() -> None:
    """Given docs/sverif/report.md, when read, then each extension function is named exposed."""
    report = (_ROOT / "docs" / "sverif" / "report.md").read_text(encoding="utf-8")
    line = next((x for x in report.splitlines() if _EXTENSION_MARK in x), None)
    assert line is not None, f"report lacks {_EXTENSION_MARK!r}"
    listed = {w.strip("`.,; ") for w in line.split(_EXTENSION_MARK, 1)[1].split(",")}
    assert listed == _extension_names()


def test_fresh_rows_replay() -> None:
    """Given fresh oracle rows, every exposed computation agrees, including f32 spectra."""
    path = _ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    if not path.parent.is_dir():
        pytest.skip("fresh rows absent from the installed package")
    seen = set()
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith(("#", "function\t")):
            continue
        name, case, graph, ints, error, oracle, _x, k64, k32, _s = line.split("\t")
        variants = [name, name + "_f32"] if name.endswith("_spectrum") else [name]
        for variant in variants:
            function = getattr(gi, variant, None)
            assert callable(function), f"{variant}: no public dispatch"
            seen.add(variant)
            args = () if ints == "-" else tuple(map(int, ints.split(";")))
            if graph == "-":
                arguments = args
            else:
                n, _, edges = graph.partition(":")
                pairs = [
                    (int(u), int(v))
                    for e in edges.split(",")
                    if e not in ("", "-")
                    for u, v in (e.split("-"),)
                ]
                arguments = (gi.from_edges(int(n), pairs), *args)
            # Spectrum wrappers allocate their output; `ints` is the oracle buffer length.
            if name.endswith("_spectrum"):
                arguments = arguments[:1]
            if error not in ("-", "Exhausted"):
                kind, _, field = error.partition(":")
                cls = gi.NoValueError if kind == "NoValue" else gi.InvalidInputError
                with pytest.raises(cls) as raised:
                    function(*arguments)
                assert not field or raised.value.field == field
                continue
            value = function(*arguments)
            if name.endswith("_spectrum"):
                assert isinstance(value, tuple), (variant, case)
                expected = tuple(map(float, oracle.split(";")))
                scale = max(1.0, *(abs(v) for v in expected))
                narrow = variant.endswith("_f32")
                bound = float(k32 if narrow else k64) * 2.0 ** (-23 if narrow else -52) * scale
                assert len(value) == len(expected), (variant, case)
                assert all(abs(a - b) <= bound for a, b in zip(value, expected, strict=True)), (
                    variant,
                    case,
                )
            else:
                assert _fresh_text(name, value) == oracle.replace(",", ";"), (
                    variant,
                    case,
                )
    constructors = {
        "complete",
        "complete_bipartite",
        "cycle",
        "empty",
        "from_edges",
        "grid",
    }
    constructors |= {"hypercube", "path", "petersen", "star", "wheel"}
    exposed = {
        n
        for n in _PUBLIC
        if callable(getattr(gi, n))
        and not isinstance(getattr(gi, n), type)
        and n not in constructors
    }
    assert seen == exposed, f"fresh coverage: {seen ^ exposed}"


def _fresh_text(name: str, value: object) -> str:
    """Write a Python result in the fresh oracle's exact text representation."""
    if name == "maximum_matching":
        assert isinstance(value, tuple)
        return str(len(value))
    if name in ("center", "periphery"):
        assert isinstance(value, tuple)
        return str(sum(1 << v for v in value))
    if name == "line_graph":
        assert isinstance(value, gi.Graph)
        degrees = sorted(a.bit_count() for a in value.adjacency[: value.n])
        return ";".join(map(str, (value.n, sum(degrees) // 2, *degrees)))
    if name == "tutte_polynomial":
        assert isinstance(value, gi.Tutte)
        return ";".join(
            map(
                str,
                (
                    value.x_degree,
                    value.y_degree,
                    *chain.from_iterable(value.coefficients),
                ),
            )
        )
    if isinstance(value, tuple):
        return ";".join(map(str, value))
    assert isinstance(value, int)
    return str(int(value))
