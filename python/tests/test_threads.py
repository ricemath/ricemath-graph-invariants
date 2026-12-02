"""Compare concurrent calls with serial results, including bits and error classes."""

import ctypes as ct
from concurrent.futures import Future, ThreadPoolExecutor
from threading import Barrier
from time import monotonic

import pytest
import ricemath_graph_invariants as gi
from ricemath_graph_invariants import _native as native
from ricemath_graph_invariants._errors import check
from test_replay import (
    FUNCTIONS,
    FixtureRow,
    _short_spectrum,
    compare_row,
    load_fixture_rows,
)


def _outcome(row: FixtureRow) -> tuple:
    function, encode = FUNCTIONS[row.name]
    try:
        if len(row.arguments) == 1:
            value = function(row.arguments[0])
        else:
            graph = gi.Graph(row.arguments[0], row.arguments[1:33])
            if row.kind != "int" and row.arguments[33] < graph.n:
                value = _short_spectrum(row, graph)
            else:
                if row.kind == "f32":
                    function = getattr(gi, row.name + "_f32")
                value = function(graph)
        return (encode(value),)
    except gi.GraphInvariantsError as error:
        return type(error), error.code, error.field


def test_threads_equal_serial() -> None:
    """Given eight threads, when all rows run four times, then serial results agree."""
    started = monotonic()
    rows, _ = load_fixture_rows()
    assert {row.name for row in rows} == FUNCTIONS.keys()
    assert all(compare_row(row) is None for row in rows)
    serial = [_outcome(row) for row in rows]
    # As docs/c-api.md specifies, C stores no state; each call owns its detail struct.
    # ctypes.CDLL releases the Python lock during the C call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            assert list(pool.map(_outcome, rows)) == serial
    assert monotonic() - started < 20


def test_code_crosses_threads_without_detail() -> None:
    """Given a null detail, when another thread decodes the code, then kind survives."""
    barrier = Barrier(2, timeout=5)

    def first_call() -> int:
        code = native.LIB.rm_graphinv_diameter(None, ct.byref(native.size()), None)
        barrier.wait()
        return code

    def second_call(first: Future[int]) -> None:
        with pytest.raises(gi.NoValueError):
            gi.diameter(gi.empty(0))
        barrier.wait()
        code = first.result(timeout=5)
        with pytest.raises(gi.NullPointerError) as caught:
            check(code, native.Detail())
        assert caught.value.code == code
        assert caught.value.kind == 3
        assert caught.value.kind_name == "null_pointer"
        assert caught.value.field == caught.value.reason == ""

    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(first_call)
        pool.submit(second_call, first).result(timeout=10)
