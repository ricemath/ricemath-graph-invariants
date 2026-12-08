"""The exception classes of pyrmathgraphinvariants._native_pyo3 against the ctypes layer."""

import ctypes as ct
import importlib.machinery
import importlib.util
import os
import sys
from types import ModuleType

import pytest
from pyrmathgraphinvariants import _errors
from pyrmathgraphinvariants._native import LIB, Detail, Graph

NAMES = ["GraphInvariantsError", "InvalidInputError", "NoValueError", "NullPointerError"]
FIELDS = "code kind kind_name position field reason expected found index expected_value found_value"


def _load() -> ModuleType:
    name = "pyrmathgraphinvariants._native_pyo3"
    path = os.environ["RICEMATH_GRAPH_INVARIANTS_PYO3"]
    loader = importlib.machinery.ExtensionFileLoader(name, path)
    spec = importlib.util.spec_from_file_location(name, path, loader=loader)
    assert spec is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    loader.exec_module(module)
    return module


NATIVE = _load()


def _same(ours: BaseException, theirs: BaseException) -> None:
    assert type(ours).__name__ == type(theirs).__name__
    for field in FIELDS.split():
        assert getattr(ours, field) == getattr(theirs, field), field
    assert str(ours) == str(theirs)
    assert ours.args == theirs.args


def test_error_classes_match_the_ctypes_layer() -> None:
    """Scenario 'error classes match the ctypes layer'."""
    for name in NAMES:
        ours, theirs = getattr(NATIVE, name), getattr(_errors, name)
        assert ours.__name__ == theirs.__name__
        assert ours.__module__ == "pyrmathgraphinvariants._native_pyo3"
        assert ours.__doc__ == theirs.__doc__
        ours_bases = [getattr(NATIVE, b.__name__, b) for b in theirs.__bases__]
        assert list(ours.__bases__) == ours_bases
    kinds = {1: NATIVE.InvalidInputError, 2: NATIVE.NoValueError, 3: NATIVE.NullPointerError}
    assert kinds == NATIVE.KINDS
    assert issubclass(NATIVE.InvalidInputError, ValueError)
    assert issubclass(NATIVE.NoValueError, ArithmeticError)


def _ctypes_error(code: int, field: str, reason: str) -> BaseException:
    detail = Detail(code=code, field=field.encode(), reason=reason.encode())
    with pytest.raises(_errors.GraphInvariantsError) as caught:
        _errors.check(code, detail)
    return caught.value


@pytest.mark.parametrize("code", [1, 2, 3, 4, 5, 6, 257, 513, 258])
def test_each_status_maps_to_the_same_class(code: int) -> None:
    """Scenario 'each status maps to the same class'."""
    theirs = _ctypes_error(code, "g", "a reason")
    with pytest.raises(NATIVE.GraphInvariantsError) as caught:
        NATIVE.check(code, "g", "a reason")
    _same(caught.value, theirs)
    NATIVE.check(0, "", "")


def _c_call(function: str, *args: object) -> BaseException:
    detail = Detail()
    code = getattr(LIB, function)(*args, ct.byref(detail))
    with pytest.raises(_errors.GraphInvariantsError) as caught:
        _errors.check(code, detail)
    return caught.value


def test_core_errors_raise_what_the_ctypes_layer_raises() -> None:
    """A real core InvalidInput and NoValue give the class, status and message of the C call."""
    with pytest.raises(NATIVE.InvalidInputError) as caught:
        NATIVE.path_order(NATIVE_MAX + 1)
    _same(caught.value, _c_call("rm_graphinv_graph_path", NATIVE_MAX + 1, ct.byref(Graph())))
    assert caught.value.position == 0
    empty = Graph()
    assert LIB.rm_graphinv_graph_empty(3, ct.byref(empty), ct.byref(Detail())) == 0
    with pytest.raises(NATIVE.NoValueError) as caught:
        NATIVE.empty_diameter(3)
    _same(caught.value, _c_call("rm_graphinv_diameter", ct.byref(empty), ct.byref(ct.c_size_t())))
    assert NATIVE.path_order(4) == 4


NATIVE_MAX = 32
