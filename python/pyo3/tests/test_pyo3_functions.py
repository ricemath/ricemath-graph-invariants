"""The public functions of pyrmathgraphinvariants._native_pyo3 against the ctypes package.

Scenarios of pyo3_parity ('public names and signatures match', 'f64 and f32 forms match') and
pyo3_functions ('buffer protocol inputs', 'bad buffer raises the ctypes error', 'invalid
arguments raise the same errors', 'GIL is released for pure math'). This project runs plain
pytest; the scenario names are in the docstrings.
"""

import importlib.machinery
import importlib.util
import inspect
import os
import sys
import threading
import time
from array import array
from collections.abc import Callable
from types import ModuleType, SimpleNamespace
from typing import Any

import pyrmathgraphinvariants
import pytest

# Typed as Any: the tests pass duck-typed graphs and raw buffers on purpose, and read __all__.
ctypes_package: Any = pyrmathgraphinvariants

# The test hooks of the dependency row GRAPHINV-PYTHON-PYO3-PYRMATHGRAPHINVARIANTS-1; they are not
# part of the ctypes API and test_pyo3_errors.py uses them.
HOOKS = {"KINDS", "check", "error_for_status", "path_order", "empty_diameter"}
# The ctypes loader error has no pyo3 meaning: the pyo3 module loads no C library.
CTYPES_ONLY = {"LibraryNotFoundError"}


def _load() -> ModuleType:
    name = "pyrmathgraphinvariants._native_pyo3"
    if name in sys.modules:
        return sys.modules[name]
    path = os.environ["RICEMATH_GRAPH_INVARIANTS_PYO3"]
    loader = importlib.machinery.ExtensionFileLoader(name, path)
    spec = importlib.util.spec_from_file_location(name, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    loader.exec_module(module)
    return module


NATIVE = _load()
PUBLIC = set(ctypes_package.__all__) - CTYPES_ONLY
FUNCTIONS = sorted(n for n in PUBLIC if callable(getattr(ctypes_package, n)) and n[0].islower())
GRAPH_FUNCTIONS = [
    n for n in FUNCTIONS if list(inspect.signature(getattr(ctypes_package, n)).parameters) == ["g"]
]
ORDER_FUNCTIONS = [n for n in FUNCTIONS if n.endswith("_count") and n not in GRAPH_FUNCTIONS]


def _shape(function: Callable) -> list[tuple[str, object, object]]:
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


# The error classes that a ctypes or pyo3 call can raise; the error itself is the compared result.
EXPECTED_ERRORS: tuple[type[BaseException], ...] = (
    ctypes_package.GraphInvariantsError,
    NATIVE.GraphInvariantsError,
    TypeError,
    ValueError,
    ArithmeticError,
    LookupError,
    BufferError,
    AttributeError,
    MemoryError,
    RuntimeError,
)


def _outcome(call: Callable[[], object]) -> tuple[object, ...]:
    try:
        return ("ok", _plain(call()))
    except EXPECTED_ERRORS as error:
        return ("error", type(error).__name__, str(error), getattr(error, "code", None))


def _plain(result: object) -> object:
    """Fields of a Graph or Tutte, and float bits, so that results compare bit for bit."""
    # Typed as Any: the Graph and Tutte classes come from Any-typed modules, so no narrowing.
    value: Any = result
    if isinstance(value, (ctypes_package.Graph, NATIVE.Graph)):
        return ("Graph", value.n, tuple(value.adjacency))
    if isinstance(value, (ctypes_package.Tutte, NATIVE.Tutte)):
        return ("Tutte", value.x_degree, value.y_degree, value.coefficients)
    if isinstance(value, tuple) and value and isinstance(value[0], float):
        return tuple(v.hex() for v in value)
    return value


def _graphs() -> list[SimpleNamespace]:
    made = [
        ctypes_package.petersen(),
        ctypes_package.path(5),
        ctypes_package.complete(5),
        ctypes_package.cycle(6),
        ctypes_package.grid(2, 3),
        ctypes_package.empty(0),
        ctypes_package.empty(3),
        ctypes_package.star(4),
    ]
    return [SimpleNamespace(n=g.n, adjacency=tuple(g.adjacency)) for g in made]


def test_public_names_and_signatures_match() -> None:
    """Scenario 'public names and signatures match'."""
    ours = {n for n in dir(NATIVE) if not n.startswith("_")} - HOOKS
    assert ours | {"__version__"} == PUBLIC
    assert NATIVE.__version__ == ctypes_package.__version__
    for name in FUNCTIONS:
        assert _shape(getattr(NATIVE, name)) == _shape(getattr(ctypes_package, name)), name
    errors = ["GraphInvariantsError", "InvalidInputError", "NoValueError", "NullPointerError"]
    for name in errors:
        ours_mro = [c.__name__ for c in getattr(NATIVE, name).__mro__]
        theirs_mro = [c.__name__ for c in getattr(ctypes_package, name).__mro__]
        assert ours_mro == theirs_mro


def test_f64_and_f32_forms_match() -> None:
    """Scenario 'f64 and f32 forms match'."""
    theirs = {n for n in FUNCTIONS if n.endswith("_f32")}
    ours = {n for n in dir(NATIVE) if n.endswith("_f32")}
    assert ours == theirs
    assert len(theirs) == 4
    for name in theirs:
        assert callable(getattr(NATIVE, name.removesuffix("_f32")))


def test_results_match_the_ctypes_layer() -> None:
    """Every function on several graphs and orders gives the ctypes result bit for bit."""
    for g in _graphs():
        for name in GRAPH_FUNCTIONS:
            theirs = _outcome(lambda name=name, g=g: getattr(ctypes_package, name)(g))
            ours = _outcome(lambda name=name, g=g: getattr(NATIVE, name)(g))
            assert ours == theirs, (name, g)
    for n in (0, 1, 2, 5, 9, 12):
        for name in ORDER_FUNCTIONS:
            theirs = _outcome(lambda name=name, n=n: getattr(ctypes_package, name)(n))
            ours = _outcome(lambda name=name, n=n: getattr(NATIVE, name)(n))
            assert ours == theirs, (name, n)
    calls = [
        ("empty", (4,)),
        ("path", (6,)),
        ("cycle", (5,)),
        ("complete", (4,)),
        ("star", (5,)),
        ("wheel", (6,)),
        ("hypercube", (3,)),
        ("complete_bipartite", (2, 3)),
        ("grid", (3, 3)),
        ("petersen", ()),
        ("from_edges", (4, [(0, 1), (1, 2), (2, 3)])),
    ]
    for name, args in calls:
        theirs = _outcome(lambda name=name, args=args: getattr(ctypes_package, name)(*args))
        ours = _outcome(lambda name=name, args=args: getattr(NATIVE, name)(*args))
        assert ours == theirs, name
    keyword = _outcome(lambda: NATIVE.complete_bipartite(b=3, a=2))
    assert keyword == _outcome(lambda: ctypes_package.complete_bipartite(b=3, a=2))


def test_buffer_protocol_inputs() -> None:
    """Scenario 'buffer protocol inputs'."""
    path = ctypes_package.path(4)
    words = list(path.adjacency)
    edges = [(0, 1), (1, 2), (2, 3)]
    inputs = [
        array("I", words),
        array("Q", words),
        memoryview(array("I", words)),
        bytes(words),
        bytearray(words),
    ]
    for adjacency in inputs:
        g = SimpleNamespace(n=path.n, adjacency=adjacency)
        for name in GRAPH_FUNCTIONS:
            theirs = _outcome(lambda name=name, g=g: getattr(ctypes_package, name)(g))
            ours = _outcome(lambda name=name, g=g: getattr(NATIVE, name)(g))
            assert ours == theirs, (name, type(adjacency))
            assert ours == _outcome(lambda name=name: getattr(ctypes_package, name)(path))
    edge_inputs = [
        [array("Q", e) for e in edges],
        [memoryview(array("I", e)) for e in edges],
        [bytes(e) for e in edges],
        (bytearray(e) for e in edges),
    ]
    for given in edge_inputs:
        listed = list(given)
        theirs = _outcome(lambda listed=listed: ctypes_package.from_edges(4, listed))
        ours = _outcome(lambda listed=listed: NATIVE.from_edges(4, listed))
        assert ours == theirs
        assert ours == ("ok", ("Graph", 4, tuple(words)))


def test_bad_buffer_raises_the_ctypes_error() -> None:
    """Scenario 'bad buffer raises the ctypes error'."""
    grid = memoryview(bytes(128)).cast("I", (4, 8))
    strided = memoryview(array("I", range(64)))[::2]
    floats = memoryview(array("d", [0.0] * 32))
    short = array("I", [0] * 31)
    adjacencies = [grid, strided, floats, short, b"\x00" * 31]
    for adjacency in adjacencies:
        g = SimpleNamespace(n=4, adjacency=adjacency)
        theirs = _outcome(lambda g=g: ctypes_package.diameter(g))
        ours = _outcome(lambda g=g: NATIVE.diameter(g))
        assert ours == theirs, adjacency
        assert ours[0] == "error"
    flat = array("Q", [0, 1, 1, 2])
    two_d = memoryview(array("Q", [0, 1, 1, 2])).cast("B").cast("Q", (2, 2))
    triple = [array("Q", [0, 1, 2])]
    for edges in (flat, two_d, triple, [memoryview(array("d", [0.0, 1.0]))]):
        theirs = _outcome(lambda edges=edges: ctypes_package.from_edges(3, edges))
        ours = _outcome(lambda edges=edges: NATIVE.from_edges(3, edges))
        assert ours == theirs, edges
        assert ours[0] == "error"


def test_invalid_arguments_raise_the_same_errors() -> None:
    """Scenario 'invalid arguments raise the same errors'."""
    bad_graphs = [
        SimpleNamespace(n=33, adjacency=(0,) * 32),
        SimpleNamespace(n=-1, adjacency=(0,) * 32),
        SimpleNamespace(n=2**32, adjacency=(0,) * 32),
        SimpleNamespace(n=3, adjacency=(2,) + (0,) * 31),
        SimpleNamespace(n=2, adjacency=(1,) + (0,) * 31),
        SimpleNamespace(n=2, adjacency=(4, 0, 1) + (0,) * 29),
        SimpleNamespace(n=2, adjacency=(0,) * 32),
        SimpleNamespace(n=1.0, adjacency=(0,) * 32),
        SimpleNamespace(n=1),
    ]
    for g in bad_graphs:
        for name in GRAPH_FUNCTIONS:
            theirs = _outcome(lambda name=name, g=g: getattr(ctypes_package, name)(g))
            ours = _outcome(lambda name=name, g=g: getattr(NATIVE, name)(g))
            assert ours == theirs, (name, g)
    for n in (-1, 2**64, 1.5, "3", 40, 10**6):
        for name in (*ORDER_FUNCTIONS, "empty", "path", "cycle", "complete", "star", "wheel"):
            theirs = _outcome(lambda name=name, n=n: getattr(ctypes_package, name)(n))
            ours = _outcome(lambda name=name, n=n: getattr(NATIVE, name)(n))
            assert ours == theirs, (name, n)
    for args in ((6, 6), (40, 1), (-1, 2)):
        for name in ("grid", "complete_bipartite"):
            theirs = _outcome(lambda name=name, args=args: getattr(ctypes_package, name)(*args))
            ours = _outcome(lambda name=name, args=args: getattr(NATIVE, name)(*args))
            assert ours == theirs, (name, args)
    edge_cases = [
        (33, [(0, 1)]),
        (3, [(0, 1), (1, 0)]),
        (3, [(0, 0)]),
        (3, [(0, 5)]),
        (3, [(0, -1)]),
        (3, [(0, 1)] * 497),
        (3, [(0, 1, 2)]),
        (-1, []),
    ]
    for n, edges in edge_cases:
        theirs = _outcome(lambda n=n, edges=edges: ctypes_package.from_edges(n, edges))
        ours = _outcome(lambda n=n, edges=edges: NATIVE.from_edges(n, edges))
        assert ours == theirs, (n, edges[:2])
    with pytest.raises(TypeError):
        NATIVE.path()
    with pytest.raises(TypeError):
        NATIVE.path(1, 2)


def _slow_call() -> Callable[[], object]:
    """Return a pure-math call that takes long enough for another thread to run during it."""
    candidates = [
        lambda: NATIVE.tutte_polynomial(NATIVE.wheel(13)),
        lambda: NATIVE.tutte_polynomial(NATIVE.complete(7)),
        lambda: NATIVE.chromatic_polynomial(NATIVE.grid(5, 6)),
        lambda: NATIVE.independence_polynomial(NATIVE.empty(28)),
        lambda: NATIVE.unlabeled_graph_count(32),
    ]
    for call in candidates:
        start = time.perf_counter()
        call()
        if time.perf_counter() - start >= 0.05:
            return call
    pytest.fail("no pyo3 call takes 50 ms; the GIL test needs a longer call")
    return candidates[0]


def test_gil_is_released_for_pure_math() -> None:
    """Scenario 'GIL is released for pure math'."""
    call = _slow_call()
    counter = [0]
    stop, started = threading.Event(), threading.Event()

    def spin() -> None:
        started.set()
        while not stop.is_set():
            counter[0] += 1

    old = sys.getswitchinterval()
    worker = threading.Thread(target=spin)
    worker.start()
    started.wait()
    # With a long switch interval, the worker runs during the call only if the call
    # releases the GIL.
    sys.setswitchinterval(1.0)
    try:
        before = counter[0]
        call()
        after = counter[0]
    finally:
        sys.setswitchinterval(old)
        stop.set()
        worker.join()
    assert after > before
