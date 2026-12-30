//! The pyo3 extension module `pyrmathgraphinvariants._native_pyo3`.
//!
//! It holds the exception classes of `pyrmathgraphinvariants/_errors.py`, with the same names,
//! base classes and fields, and maps each core [`Error`] to the class that the ctypes layer
//! raises for the same C status. The status encoding is the one of `capi/src/lib.rs`
//! (`error_code`, `rm_graphinv_error_kind`, `rm_graphinv_error_kind_name`); `capi/` is a
//! dependency only to keep the C exports in the module file (`keep.rs`).

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple, PyType};
use ricemath_graph_invariants::{Error, Graph, diameter};

mod functions;
mod keep;

/// The import name of this module.
pub(crate) const MODULE: &str = "pyrmathgraphinvariants._native_pyo3";

/// The status kind of an invalid input (C `invalid_input`).
const INVALID_INPUT: i32 = 1;
/// The status kind of a missing value (C `no_value`).
const NO_VALUE: i32 = 2;
/// The status kind of a null C pointer (C `null_pointer`).
const NULL_POINTER: i32 = 3;
/// The status kind of an error the C layer does not know (C `unknown_error`).
const UNKNOWN_ERROR: i32 = 5;

/// The C status of a core error, as `capi` `error_code` encodes it: the kind in the low byte
/// and, for an invalid input, the one-based position of the named input above it.
fn status(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            INVALID_INPUT
                + inputs
                    .iter()
                    .position(|v| v == name)
                    .and_then(|k| i32::try_from(k + 1).ok())
                    .and_then(|k| k.checked_mul(256))
                    .unwrap_or(0)
        }
        Error::NoValue { .. } => NO_VALUE,
        _ => UNKNOWN_ERROR,
    }
}

/// The name of a status kind, as `rm_graphinv_error_kind_name` gives it.
fn kind_name(kind: i32) -> &'static str {
    match kind {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// The name of the class that the ctypes `check` raises for a status kind.
fn class_name(kind: i32) -> &'static str {
    match kind {
        INVALID_INPUT => "InvalidInputError",
        NO_VALUE => "NoValueError",
        NULL_POINTER => "NullPointerError",
        _ => "GraphInvariantsError",
    }
}

/// Makes the Python exception for status `code`, with the fields of the ctypes class.
fn exception(m: &Bound<'_, PyModule>, code: i32, field: &str, reason: &str) -> PyResult<PyErr> {
    let kind = code & 255;
    let name = kind_name(kind);
    let class = m.getattr(class_name(kind))?;
    let error = class.call1((format!("{name}: {field}: {reason}"),))?;
    error.setattr("code", code)?;
    error.setattr("kind", kind)?;
    error.setattr("kind_name", name)?;
    let position = if code >= 256 {
        Some((code >> 8) - 1)
    } else {
        None
    };
    error.setattr("position", position)?;
    error.setattr("field", field)?;
    error.setattr("reason", reason)?;
    for absent in [
        "expected",
        "found",
        "index",
        "expected_value",
        "found_value",
    ] {
        error.setattr(absent, m.py().None())?;
    }
    Ok(PyErr::from_value(error))
}

/// Converts a core error of a call whose inputs have the names `inputs` into the exception
/// that the ctypes layer raises for the same C status.
pub(crate) fn to_py(m: &Bound<'_, PyModule>, e: &Error, inputs: &[&str]) -> PyErr {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    exception(m, status(e, inputs), field, reason).unwrap_or_else(|failure| failure)
}

/// Builds the path graph on `n` vertices and returns its order; a core error is raised as the
/// class of its C status (the C function `rm_graphinv_graph_path` has the input `n`).
#[pyfunction]
#[pyo3(pass_module)]
fn path_order(m: &Bound<'_, PyModule>, n: usize) -> PyResult<usize> {
    Graph::path(n)
        .map(|g| g.order())
        .map_err(|e| to_py(m, &e, &["n"]))
}

/// Returns the diameter of the graph on `n` vertices with no edges; a core error is raised as
/// the class of its C status (the C function `rm_graphinv_diameter` has the input `g`).
#[pyfunction]
#[pyo3(pass_module)]
fn empty_diameter(m: &Bound<'_, PyModule>, n: usize) -> PyResult<usize> {
    let g = Graph::empty(n).map_err(|e| to_py(m, &e, &["n"]))?;
    diameter(&g).map_err(|e| to_py(m, &e, &["g"]))
}

/// Makes the exception class for status `code`, as the ctypes layer would raise it, with the
/// detail field and reason copied in. A test hook for the status mapping.
#[pyfunction]
#[pyo3(pass_module)]
fn error_for_status(
    m: &Bound<'_, PyModule>,
    code: i32,
    field: &str,
    reason: &str,
) -> PyResult<PyErr> {
    exception(m, code, field, reason)
}

/// Raises the exception for status `code`; a nonzero status always raises.
#[pyfunction]
#[pyo3(pass_module)]
fn check(m: &Bound<'_, PyModule>, code: i32, field: &str, reason: &str) -> PyResult<()> {
    if code == 0 {
        return Ok(());
    }
    Err(error_for_status(m, code, field, reason)?)
}

/// Makes a Python class `name` with the bases `bases` and the docstring `doc`.
fn class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &[Bound<'py, PyType>],
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", MODULE)?;
    namespace.set_item("__doc__", doc)?;
    let bases = PyTuple::new(py, bases)?;
    py.get_type::<PyType>().call1((name, bases, namespace))
}

/// The module `pyrmathgraphinvariants._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = class(
        py,
        "GraphInvariantsError",
        &[py.get_type::<PyException>()],
        "A native failure with optional numeric detail fields.",
    )?;
    let base_type = base.cast::<PyType>()?.clone();
    let classes = [
        (
            "InvalidInputError",
            py.get_type::<PyValueError>(),
            "A core input is invalid (kind 1).",
        ),
        (
            "NoValueError",
            py.get_type::<PyArithmeticError>(),
            "The requested value does not exist or overflows (kind 2).",
        ),
    ];
    m.add("GraphInvariantsError", &base)?;
    let kinds = PyDict::new(py);
    for (kind, (name, extra, doc)) in (INVALID_INPUT..).zip(classes) {
        let made = class(py, name, &[base_type.clone(), extra], doc)?;
        kinds.set_item(kind, &made)?;
        m.add(name, made)?;
    }
    let null = class(
        py,
        "NullPointerError",
        &[base_type],
        "A required C pointer is null (kind 3).",
    )?;
    kinds.set_item(NULL_POINTER, &null)?;
    m.add("NullPointerError", null)?;
    m.add("KINDS", kinds)?;
    m.add_function(wrap_pyfunction!(check, m)?)?;
    m.add_function(wrap_pyfunction!(error_for_status, m)?)?;
    m.add_function(wrap_pyfunction!(path_order, m)?)?;
    m.add_function(wrap_pyfunction!(empty_diameter, m)?)?;
    functions::register(m)?;
    Ok(())
}
