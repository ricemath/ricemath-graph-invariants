//! The public functions of the ctypes package `pyrmathgraphinvariants`, grouped by the source
//! module of the core crate. Each function has the name, parameter names and order of the
//! ctypes function, checks its arguments as `_functions.py` (`_size`, `_graph`) and the C
//! boundary (`capi` `build`) do, and raises the same error class and message.
//!
//! Sequence and buffer inputs (`adjacency`, `edges`) are read through the Python sequence
//! protocol, as the ctypes layer reads them, so that `array.array`, bytes-like objects and
//! memoryviews give the same results and a buffer of the wrong shape raises the same error.
//! The core math runs with the GIL released (`Python::detach`); no call runs Python code.

use pyo3::exceptions::{PyOverflowError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyInt, PyList, PyTuple};
use ricemath_graph_invariants::{Error, Graph, IntPoly, TuttePoly};

use crate::to_py;

/// The message of the ctypes `_size` check.
const SIZE_MESSAGE: &str = "integer must fit size_t";
/// The message of the ctypes `_graph` check.
const GRAPH_MESSAGE: &str = "graph requires a uint32 order and 32 uint32 adjacency words";
/// The C input names of a function of one graph.
const GRAPH_INPUTS: &[&str] = &["g", "out"];
/// The C input names of a function of one order.
const ORDER_INPUTS: &[&str] = &["n", "out"];
/// The C input names of a spectrum function.
const SPECTRUM_INPUTS: &[&str] = &["g", "out", "out_len", "count"];
/// The largest number of edge pairs that the C `rm_graphinv_graph_from_edges` reads.
const MAX_PAIRS: usize = 496;

/// The plain graph record of the C layer: an order and 32 adjacency words.
#[derive(Clone, Copy, Debug)]
struct Plain {
    /// The order.
    n: u32,
    /// Bit v of word u is the edge {u, v}.
    adjacency: [u32; 32],
}

/// Checks an integer as the ctypes `_size` does.
fn size(value: &Bound<'_, PyAny>) -> PyResult<usize> {
    if value.is_instance_of::<PyInt>()
        && let Ok(v) = value.extract::<usize>()
    {
        return Ok(v);
    }
    Err(PyOverflowError::new_err(SIZE_MESSAGE))
}

/// Reads a graph object (attributes `n` and `adjacency`) as the ctypes `_graph` does.
fn plain(value: &Bound<'_, PyAny>) -> PyResult<Plain> {
    let py = value.py();
    let adjacency = value.getattr("adjacency")?;
    if adjacency.len()? != 32 {
        return Err(PyValueError::new_err(GRAPH_MESSAGE));
    }
    let n = value.getattr("n")?;
    let mut words = vec![n];
    for word in adjacency.try_iter()? {
        words.push(word?);
    }
    let zero = 0_u32.into_pyobject(py)?;
    let limit = (1_u64 << 32).into_pyobject(py)?;
    for word in &words {
        if !(zero.le(word)? && word.lt(&limit)?) {
            return Err(PyValueError::new_err(GRAPH_MESSAGE));
        }
    }
    let mut out = Plain {
        n: 0,
        adjacency: [0; 32],
    };
    let mut iter = words.iter();
    if let Some(order) = iter.next() {
        out.n = order.extract()?;
    }
    for (slot, word) in out.adjacency.iter_mut().zip(iter) {
        *slot = word.extract()?;
    }
    Ok(out)
}

/// Validates the plain record and rebuilds the core graph, as `capi` `build` does.
fn build(g: &Plain) -> Result<Graph, Error> {
    let invalid = |reason| Error::InvalidInput { name: "g", reason };
    if g.n > 32 {
        return Err(invalid("n must be at most 32"));
    }
    let n = usize::try_from(g.n).unwrap_or(0);
    let mut graph = Graph::empty(n)?;
    for (u, &bits) in g.adjacency.iter().enumerate() {
        for v in 0..32 {
            let set = bits & (1 << v) != 0;
            let outside = u >= n || v >= n;
            let reverse = g.adjacency.get(v).copied().unwrap_or(0) & (1 << u) != 0;
            if set && (outside || u == v || !reverse) {
                return Err(invalid(
                    "adjacency must be symmetric, without loops and without bits at or above n",
                ));
            }
            if set && u < v {
                graph = graph.with_edge(u, v);
            }
        }
    }
    Ok(graph)
}

/// Makes the module `Graph` object of a core graph.
fn graph_out(m: &Bound<'_, PyModule>, g: &Graph) -> PyResult<Py<PyAny>> {
    let py = m.py();
    let n = u32::try_from(g.order()).unwrap_or(0);
    let words = PyTuple::new(py, (0..32).map(|v| g.neighbors(v)))?;
    Ok(m.getattr("Graph")?.call1((n, words))?.unbind())
}

/// The coefficients of a polynomial in ascending powers, as a tuple.
fn poly_out(py: Python<'_>, p: &IntPoly) -> PyResult<Py<PyAny>> {
    let coefficients: Vec<i128> = (0..=p.degree()).map(|k| p.coefficient(k)).collect();
    Ok(PyTuple::new(py, coefficients)?.into_any().unbind())
}

/// Makes the module `Tutte` object of a Tutte polynomial.
fn tutte_out(m: &Bound<'_, PyModule>, t: &TuttePoly) -> PyResult<Py<PyAny>> {
    let py = m.py();
    let mut rows = Vec::new();
    for i in 0..=t.x_degree() {
        let row: Vec<u64> = (0..=t.y_degree()).map(|j| t.coefficient(i, j)).collect();
        rows.push(PyTuple::new(py, row)?);
    }
    let coefficients = PyTuple::new(py, rows)?;
    let tutte = m.getattr("Tutte")?;
    Ok(tutte
        .call1((t.x_degree(), t.y_degree(), coefficients))?
        .unbind())
}

/// Runs `f` on the graph `g` with the GIL released and maps a core error to the ctypes class.
fn on_graph<T: Send>(
    m: &Bound<'_, PyModule>,
    g: &Bound<'_, PyAny>,
    inputs: &[&str],
    f: impl FnOnce(&Graph) -> Result<T, Error> + Send,
) -> PyResult<T> {
    let p = plain(g)?;
    m.py()
        .detach(move || build(&p).and_then(|graph| f(&graph)))
        .map_err(|e| to_py(m, &e, inputs))
}

// ---- graph: constructors (`Graph::empty` .. `Graph::from_edges`) ----

/// Defines a constructor with `usize` inputs that returns a `Graph`.
macro_rules! builder {
    ($name:ident, $doc:literal, $core:expr $(, $arg:ident)*) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($arg),*))]
        fn $name(m: &Bound<'_, PyModule>, $($arg: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $(let $arg = size($arg)?;)*
            let g = m
                .py()
                .detach(move || ($core)($($arg),*))
                .map_err(|e| to_py(m, &e, &[$(stringify!($arg),)* "out"]))?;
            graph_out(m, &g)
        }
    };
}

builder!(
    empty,
    "Return empty through the C library.",
    Graph::empty,
    n
);
builder!(path, "Return path through the C library.", Graph::path, n);
builder!(
    cycle,
    "Return cycle through the C library.",
    Graph::cycle,
    n
);
builder!(
    complete,
    "Return complete through the C library.",
    Graph::complete,
    n
);
builder!(star, "Return star through the C library.", Graph::star, n);
builder!(
    wheel,
    "Return wheel through the C library.",
    Graph::wheel,
    n
);
builder!(
    hypercube,
    "Return hypercube through the C library.",
    Graph::hypercube,
    d
);
builder!(
    complete_bipartite,
    "Return complete bipartite through the C library.",
    Graph::complete_bipartite,
    a,
    b
);
builder!(
    grid,
    "Return grid through the C library.",
    Graph::grid,
    r,
    c
);
builder!(petersen, "Return petersen through the C library.", || {
    Ok::<Graph, Error>(Graph::petersen())
});

/// Return from edges through the C library.
#[pyfunction]
#[pyo3(pass_module, signature = (n, edges))]
fn from_edges(
    m: &Bound<'_, PyModule>,
    n: &Bound<'_, PyAny>,
    edges: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let mut items = Vec::new();
    for edge in edges.try_iter()? {
        items.push(edge?);
    }
    let mut flat = Vec::new();
    for edge in &items {
        for v in edge.try_iter()? {
            flat.push(size(&v?)?);
        }
    }
    for edge in &items {
        if edge.len()? != 2 {
            return Err(PyValueError::new_err("each edge must have two endpoints"));
        }
    }
    let n = size(n)?;
    let count = items.len();
    let g = m
        .py()
        .detach(move || {
            Graph::empty(n)?;
            if count > MAX_PAIRS {
                return Err(Error::InvalidInput {
                    name: "edges",
                    reason: "at most 496 pairs",
                });
            }
            let pairs: Vec<[usize; 2]> = flat
                .chunks_exact(2)
                .map(|pair| [pair.first().copied(), pair.get(1).copied()])
                .map(|[u, v]| [u.unwrap_or(0), v.unwrap_or(0)])
                .collect();
            Graph::from_edges(n, &pairs)
        })
        .map_err(|e| to_py(m, &e, &["n", "edges", "edge_count", "out"]))?;
    graph_out(m, &g)
}

// ---- metric, chromatic, independence, matching, trees: integer functions of one graph ----

/// Defines an integer function of one graph.
macro_rules! of_graph {
    ($name:ident, $doc:literal, $out:ty, $call:expr) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (g))]
        fn $name(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<$out> {
            on_graph(m, g, GRAPH_INPUTS, $call)
        }
    };
}

// chromatic
of_graph!(
    chromatic_number,
    "Return chromatic number through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::chromatic_number(g))
);
// independence
of_graph!(
    independence_number,
    "Return independence number through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::independence_number(g))
);
of_graph!(
    clique_number,
    "Return clique number through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::clique_number(g))
);
// metric
of_graph!(
    component_count,
    "Return component count through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::component_count(g))
);
of_graph!(
    diameter,
    "Return diameter through the C library.",
    usize,
    ricemath_graph_invariants::diameter
);
of_graph!(
    radius,
    "Return radius through the C library.",
    usize,
    ricemath_graph_invariants::radius
);
of_graph!(
    girth,
    "Return girth through the C library.",
    usize,
    ricemath_graph_invariants::girth
);
of_graph!(
    triangle_count,
    "Return triangle count through the C library.",
    u64,
    |g: &Graph| Ok(ricemath_graph_invariants::triangle_count(g))
);
of_graph!(
    wiener_index,
    "Return wiener index through the C library.",
    u64,
    ricemath_graph_invariants::wiener_index
);
// matching
of_graph!(
    perfect_matching_count,
    "Return perfect matching count through the C library.",
    u128,
    |g: &Graph| Ok(ricemath_graph_invariants::perfect_matching_count(g))
);
// trees
of_graph!(
    spanning_tree_count,
    "Return spanning tree count through the C library.",
    u128,
    ricemath_graph_invariants::spanning_tree_count
);

// ---- families: counts of one order ----

/// Defines a count of graphs on `n` vertices.
macro_rules! of_order {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (n))]
        fn $name(m: &Bound<'_, PyModule>, n: &Bound<'_, PyAny>) -> PyResult<u128> {
            let n = size(n)?;
            m.py()
                .detach(move || ricemath_graph_invariants::families::$name(n))
                .map_err(|e| to_py(m, &e, ORDER_INPUTS))
        }
    };
}

of_order!(
    labeled_graph_count,
    "Return labeled graph count through the C library."
);
of_order!(
    connected_labeled_graph_count,
    "Return connected labeled graph count through the C library."
);
of_order!(
    labeled_tree_count,
    "Return labeled tree count through the C library."
);
of_order!(
    unlabeled_graph_count,
    "Return unlabeled graph count through the C library."
);
of_order!(
    unlabeled_tree_count,
    "Return unlabeled tree count through the C library."
);

// ---- charpoly, chromatic, matching, independence, tutte: polynomials ----

/// Defines a polynomial of one graph, in ascending powers.
macro_rules! polynomial {
    ($name:ident, $doc:literal, $call:expr) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (g))]
        fn $name(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
            let p = on_graph(m, g, GRAPH_INPUTS, $call)?;
            poly_out(m.py(), &p)
        }
    };
}

// charpoly
polynomial!(
    characteristic_polynomial,
    "Return characteristic polynomial in ascending powers.",
    ricemath_graph_invariants::characteristic_polynomial
);
polynomial!(
    laplacian_characteristic_polynomial,
    "Return laplacian characteristic polynomial in ascending powers.",
    ricemath_graph_invariants::laplacian_characteristic_polynomial
);
// chromatic
polynomial!(
    chromatic_polynomial,
    "Return chromatic polynomial in ascending powers.",
    |g: &Graph| Ok(ricemath_graph_invariants::chromatic_polynomial(g))
);
// matching
polynomial!(
    matching_polynomial,
    "Return matching polynomial in ascending powers.",
    |g: &Graph| Ok(ricemath_graph_invariants::matching_polynomial(g))
);
// independence
polynomial!(
    independence_polynomial,
    "Return independence polynomial in ascending powers.",
    |g: &Graph| Ok(ricemath_graph_invariants::independence_polynomial(g))
);
polynomial!(
    clique_polynomial,
    "Return clique polynomial in ascending powers.",
    |g: &Graph| Ok(ricemath_graph_invariants::clique_polynomial(g))
);

// tutte
/// Return tutte polynomial in ascending powers.
#[pyfunction]
#[pyo3(pass_module, signature = (g))]
fn tutte_polynomial(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let t = on_graph(
        m,
        g,
        GRAPH_INPUTS,
        ricemath_graph_invariants::tutte_polynomial,
    )?;
    tutte_out(m, &t)
}

// ---- spectrum: f64 and f32 forms ----

/// Defines a spectrum function for one scalar type, returning a tuple of floats.
macro_rules! spectrum {
    ($name:ident, $doc:literal, $core:ident, $ty:ty) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (g))]
        fn $name(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
            let values = on_graph(m, g, SPECTRUM_INPUTS, |graph| {
                let mut values: [$ty; 32] = [0.0; 32];
                let count = ricemath_graph_invariants::spectrum::$core(graph, &mut values)?;
                Ok(values.get(..count).unwrap_or(&[]).to_vec())
            })?;
            Ok(PyTuple::new(m.py(), values)?.into_any().unbind())
        }
    };
}

spectrum!(
    adjacency_spectrum,
    "Return the adjacency spectrum in ascending order.",
    adjacency_spectrum,
    f64
);
spectrum!(
    adjacency_spectrum_f32,
    "Return the adjacency spectrum with f32 precision.",
    adjacency_spectrum,
    f32
);
spectrum!(
    laplacian_spectrum,
    "Return the laplacian spectrum in ascending order.",
    laplacian_spectrum,
    f64
);
spectrum!(
    laplacian_spectrum_f32,
    "Return the laplacian spectrum with f32 precision.",
    laplacian_spectrum,
    f32
);
spectrum!(
    signless_laplacian_spectrum,
    "Return the signless laplacian spectrum in ascending order.",
    signless_laplacian_spectrum,
    f64
);
spectrum!(
    signless_laplacian_spectrum_f32,
    "Return the signless laplacian spectrum with f32 precision.",
    signless_laplacian_spectrum,
    f32
);
spectrum!(
    normalized_laplacian_spectrum,
    "Return the normalized laplacian spectrum in ascending order.",
    normalized_laplacian_spectrum,
    f64
);
spectrum!(
    normalized_laplacian_spectrum_f32,
    "Return the normalized laplacian spectrum with f32 precision.",
    normalized_laplacian_spectrum,
    f32
);

// ---- added functions: integers of one graph ----
of_graph!(
    acyclic_orientation_count,
    "Return acyclic orientation count through the C library.",
    u128,
    ricemath_graph_invariants::chromatic::acyclic_orientation_count
);
of_graph!(
    chromatic_index,
    "Return chromatic index through the C library.",
    usize,
    ricemath_graph_invariants::chromatic::chromatic_index
);
of_graph!(
    degree_distance,
    "Return degree distance through the C library.",
    u64,
    ricemath_graph_invariants::metric::degree_distance
);
of_graph!(
    gutman_index,
    "Return gutman index through the C library.",
    u64,
    ricemath_graph_invariants::metric::gutman_index
);
of_graph!(
    hyper_wiener_index,
    "Return hyper wiener index through the C library.",
    u64,
    ricemath_graph_invariants::metric::hyper_wiener_index
);
of_graph!(
    odd_girth,
    "Return odd girth through the C library.",
    usize,
    ricemath_graph_invariants::metric::odd_girth
);
of_graph!(
    domination_number,
    "Return domination number through the C library.",
    usize,
    ricemath_graph_invariants::independence::domination_number
);
of_graph!(
    independent_domination_number,
    "Return independent domination number through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::independence::independent_domination_number(g))
);
of_graph!(
    vertex_cover_number,
    "Return vertex cover number through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::independence::vertex_cover_number(g))
);
of_graph!(
    edge_cover_number,
    "Return edge cover number through the C library.",
    usize,
    ricemath_graph_invariants::matching::edge_cover_number
);
of_graph!(
    hosoya_index,
    "Return hosoya index through the C library.",
    u128,
    |g: &Graph| Ok(ricemath_graph_invariants::matching::hosoya_index(g))
);
of_graph!(
    matching_number,
    "Return matching number through the C library.",
    usize,
    |g: &Graph| Ok(ricemath_graph_invariants::matching::matching_number(g))
);
of_graph!(
    is_bipartite,
    "Return is bipartite through the C library.",
    bool,
    |g: &Graph| Ok(ricemath_graph_invariants::metric::is_bipartite(g))
);

// ---- added functions: counts of one order ----
of_order!(
    labeled_bicoloured_graph_count,
    "Return labeled bicoloured graph count through the C library."
);
of_order!(
    labeled_even_graph_count,
    "Return labeled even graph count through the C library."
);
of_order!(
    labeled_forest_count,
    "Return labeled forest count through the C library."
);
of_order!(
    labeled_rooted_tree_count,
    "Return labeled rooted tree count through the C library."
);
of_order!(
    unlabeled_connected_graph_count,
    "Return unlabeled connected graph count through the C library."
);
of_order!(
    unlabeled_forest_count,
    "Return unlabeled forest count through the C library."
);
of_order!(
    unlabeled_rooted_tree_count,
    "Return unlabeled rooted tree count through the C library."
);

// ---- added functions: polynomials ----
polynomial!(
    distance_characteristic_polynomial,
    "Return distance characteristic polynomial in ascending powers.",
    ricemath_graph_invariants::charpoly::distance_characteristic_polynomial
);
polynomial!(
    domination_polynomial,
    "Return domination polynomial in ascending powers.",
    ricemath_graph_invariants::independence::domination_polynomial
);
polynomial!(
    flow_polynomial,
    "Return flow polynomial in ascending powers.",
    ricemath_graph_invariants::tutte::flow_polynomial
);
polynomial!(
    reliability_polynomial,
    "Return reliability polynomial in ascending powers.",
    ricemath_graph_invariants::tutte::reliability_polynomial
);
polynomial!(
    seidel_characteristic_polynomial,
    "Return seidel characteristic polynomial in ascending powers.",
    ricemath_graph_invariants::charpoly::seidel_characteristic_polynomial
);
polynomial!(
    signless_laplacian_characteristic_polynomial,
    "Return signless laplacian characteristic polynomial in ascending powers.",
    ricemath_graph_invariants::charpoly::signless_laplacian_characteristic_polynomial
);

// ---- added functions: a graph and a second integer ----

/// Defines a function of a graph and a `u32` count.
macro_rules! of_graph_k {
    ($name:ident, $doc:literal, $module:ident) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module, signature = (g, k))]
        fn $name(
            m: &Bound<'_, PyModule>,
            g: &Bound<'_, PyAny>,
            k: &Bound<'_, PyAny>,
        ) -> PyResult<u128> {
            let k = unsigned(k, "k", u64::from(u32::MAX))?;
            let k = u32::try_from(k).unwrap_or(u32::MAX);
            on_graph(m, g, &["g", "k", "out"], move |graph| {
                ricemath_graph_invariants::$module::$name(graph, k)
            })
        }
    };
}

/// Checks an unsigned integer as the ctypes `_unsigned` does.
fn unsigned(value: &Bound<'_, PyAny>, field: &str, limit: u64) -> PyResult<u64> {
    if value.is_instance_of::<PyInt>()
        && let Ok(v) = value.extract::<u64>()
        && v <= limit
    {
        return Ok(v);
    }
    Err(PyOverflowError::new_err(format!(
        "{field} must be an integer in 0..{limit}"
    )))
}

of_graph_k!(
    walk_count,
    "Return walk count of a graph and the integer `k`.",
    charpoly
);
of_graph_k!(
    closed_walk_count,
    "Return closed walk count of a graph and the integer `k`.",
    charpoly
);
of_graph_k!(
    proper_colouring_count,
    "Return proper colouring count of a graph and the integer `k`.",
    chromatic
);

/// Return eccentricity of a graph and the integer `v`.
#[pyfunction]
#[pyo3(pass_module, signature = (g, v))]
fn eccentricity(
    m: &Bound<'_, PyModule>,
    g: &Bound<'_, PyAny>,
    v: &Bound<'_, PyAny>,
) -> PyResult<usize> {
    let v = unsigned(v, "v", u64::try_from(usize::MAX).unwrap_or(u64::MAX))?;
    let v = usize::try_from(v).unwrap_or(usize::MAX);
    on_graph(m, g, &["g", "v", "out"], move |graph| {
        ricemath_graph_invariants::metric::eccentricity(graph, v)
    })
}

/// The vertices of a bit set, in ascending order, as a tuple.
fn vertices_out(py: Python<'_>, mask: u32) -> PyResult<Py<PyAny>> {
    let vertices: Vec<u32> = (0..32_u32).filter(|v| mask >> v & 1 == 1).collect();
    Ok(PyTuple::new(py, vertices)?.into_any().unbind())
}

/// Return the center vertices in ascending order.
#[pyfunction]
#[pyo3(pass_module, signature = (g))]
fn center(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let mask = on_graph(
        m,
        g,
        GRAPH_INPUTS,
        ricemath_graph_invariants::metric::center,
    )?;
    vertices_out(m.py(), mask)
}

/// Return the periphery vertices in ascending order.
#[pyfunction]
#[pyo3(pass_module, signature = (g))]
fn periphery(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let mask = on_graph(
        m,
        g,
        GRAPH_INPUTS,
        ricemath_graph_invariants::metric::periphery,
    )?;
    vertices_out(m.py(), mask)
}

/// Return the line graph; vertices are the edges of `g` in lexicographic order.
#[pyfunction]
#[pyo3(pass_module, signature = (g))]
fn line_graph(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let line = on_graph(
        m,
        g,
        GRAPH_INPUTS,
        ricemath_graph_invariants::chromatic::line_graph,
    )?;
    graph_out(m, &line)
}

/// Return the edges of one maximum matching as (u, v) pairs.
#[pyfunction]
#[pyo3(pass_module, signature = (g))]
fn maximum_matching(m: &Bound<'_, PyModule>, g: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let pairs = on_graph(m, g, &["g", "out", "out_len", "count"], |graph| {
        let mut out = [[0_usize; 2]; 16];
        let count = ricemath_graph_invariants::matching::maximum_matching(graph, &mut out)?;
        Ok(out.get(..count).unwrap_or(&[]).to_vec())
    })?;
    Ok(
        PyTuple::new(m.py(), pairs.into_iter().map(|[u, v]| (u, v)))?
            .into_any()
            .unbind(),
    )
}

/// Makes a frozen dataclass `name` with the fields `fields` in this module.
fn dataclass<'py>(
    m: &Bound<'py, PyModule>,
    name: &str,
    fields: &[&str],
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let py = m.py();
    let kwargs = PyDict::new(py);
    kwargs.set_item("frozen", true)?;
    let fields = PyList::new(py, fields)?;
    let class = py
        .import("dataclasses")?
        .getattr("make_dataclass")?
        .call((name, fields), Some(&kwargs))?;
    class.setattr("__module__", crate::MODULE)?;
    class.setattr("__doc__", doc)?;
    Ok(class)
}

/// Adds the value classes and every public function of the ctypes package to `m`.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add(
        "Graph",
        dataclass(
            m,
            "Graph",
            &["n", "adjacency"],
            "Simple undirected graph represented by 32 adjacency words.",
        )?,
    )?;
    m.add(
        "Tutte",
        dataclass(
            m,
            "Tutte",
            &["x_degree", "y_degree", "coefficients"],
            "Coefficients of x^i y^j at coefficients[i][j], in ascending powers.",
        )?,
    )?;
    m.add("__version__", ricemath_graph_invariants::VERSION)?;
    // graph
    m.add_function(wrap_pyfunction!(empty, m)?)?;
    m.add_function(wrap_pyfunction!(path, m)?)?;
    m.add_function(wrap_pyfunction!(cycle, m)?)?;
    m.add_function(wrap_pyfunction!(complete, m)?)?;
    m.add_function(wrap_pyfunction!(star, m)?)?;
    m.add_function(wrap_pyfunction!(wheel, m)?)?;
    m.add_function(wrap_pyfunction!(hypercube, m)?)?;
    m.add_function(wrap_pyfunction!(complete_bipartite, m)?)?;
    m.add_function(wrap_pyfunction!(grid, m)?)?;
    m.add_function(wrap_pyfunction!(petersen, m)?)?;
    m.add_function(wrap_pyfunction!(from_edges, m)?)?;
    // metric
    m.add_function(wrap_pyfunction!(component_count, m)?)?;
    m.add_function(wrap_pyfunction!(diameter, m)?)?;
    m.add_function(wrap_pyfunction!(radius, m)?)?;
    m.add_function(wrap_pyfunction!(girth, m)?)?;
    m.add_function(wrap_pyfunction!(triangle_count, m)?)?;
    m.add_function(wrap_pyfunction!(wiener_index, m)?)?;
    // chromatic
    m.add_function(wrap_pyfunction!(chromatic_number, m)?)?;
    m.add_function(wrap_pyfunction!(chromatic_polynomial, m)?)?;
    // independence
    m.add_function(wrap_pyfunction!(independence_number, m)?)?;
    m.add_function(wrap_pyfunction!(clique_number, m)?)?;
    m.add_function(wrap_pyfunction!(independence_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(clique_polynomial, m)?)?;
    // matching
    m.add_function(wrap_pyfunction!(perfect_matching_count, m)?)?;
    m.add_function(wrap_pyfunction!(matching_polynomial, m)?)?;
    // trees
    m.add_function(wrap_pyfunction!(spanning_tree_count, m)?)?;
    // families
    m.add_function(wrap_pyfunction!(labeled_graph_count, m)?)?;
    m.add_function(wrap_pyfunction!(connected_labeled_graph_count, m)?)?;
    m.add_function(wrap_pyfunction!(labeled_tree_count, m)?)?;
    m.add_function(wrap_pyfunction!(unlabeled_graph_count, m)?)?;
    m.add_function(wrap_pyfunction!(unlabeled_tree_count, m)?)?;
    // charpoly
    m.add_function(wrap_pyfunction!(characteristic_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(laplacian_characteristic_polynomial, m)?)?;
    // tutte
    m.add_function(wrap_pyfunction!(tutte_polynomial, m)?)?;
    // spectrum
    m.add_function(wrap_pyfunction!(adjacency_spectrum, m)?)?;
    m.add_function(wrap_pyfunction!(adjacency_spectrum_f32, m)?)?;
    m.add_function(wrap_pyfunction!(laplacian_spectrum, m)?)?;
    m.add_function(wrap_pyfunction!(laplacian_spectrum_f32, m)?)?;
    m.add_function(wrap_pyfunction!(signless_laplacian_spectrum, m)?)?;
    m.add_function(wrap_pyfunction!(signless_laplacian_spectrum_f32, m)?)?;
    m.add_function(wrap_pyfunction!(normalized_laplacian_spectrum, m)?)?;
    m.add_function(wrap_pyfunction!(normalized_laplacian_spectrum_f32, m)?)?;
    register_more(m)
}

/// Adds the invariants that were added after the first release set.
fn register_more(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(acyclic_orientation_count, m)?)?;
    m.add_function(wrap_pyfunction!(chromatic_index, m)?)?;
    m.add_function(wrap_pyfunction!(degree_distance, m)?)?;
    m.add_function(wrap_pyfunction!(gutman_index, m)?)?;
    m.add_function(wrap_pyfunction!(hyper_wiener_index, m)?)?;
    m.add_function(wrap_pyfunction!(odd_girth, m)?)?;
    m.add_function(wrap_pyfunction!(domination_number, m)?)?;
    m.add_function(wrap_pyfunction!(independent_domination_number, m)?)?;
    m.add_function(wrap_pyfunction!(vertex_cover_number, m)?)?;
    m.add_function(wrap_pyfunction!(edge_cover_number, m)?)?;
    m.add_function(wrap_pyfunction!(hosoya_index, m)?)?;
    m.add_function(wrap_pyfunction!(matching_number, m)?)?;
    m.add_function(wrap_pyfunction!(is_bipartite, m)?)?;
    m.add_function(wrap_pyfunction!(labeled_bicoloured_graph_count, m)?)?;
    m.add_function(wrap_pyfunction!(labeled_even_graph_count, m)?)?;
    m.add_function(wrap_pyfunction!(labeled_forest_count, m)?)?;
    m.add_function(wrap_pyfunction!(labeled_rooted_tree_count, m)?)?;
    m.add_function(wrap_pyfunction!(unlabeled_connected_graph_count, m)?)?;
    m.add_function(wrap_pyfunction!(unlabeled_forest_count, m)?)?;
    m.add_function(wrap_pyfunction!(unlabeled_rooted_tree_count, m)?)?;
    m.add_function(wrap_pyfunction!(distance_characteristic_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(domination_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(flow_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(reliability_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(seidel_characteristic_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(
        signless_laplacian_characteristic_polynomial,
        m
    )?)?;
    m.add_function(wrap_pyfunction!(walk_count, m)?)?;
    m.add_function(wrap_pyfunction!(closed_walk_count, m)?)?;
    m.add_function(wrap_pyfunction!(proper_colouring_count, m)?)?;
    m.add_function(wrap_pyfunction!(eccentricity, m)?)?;
    m.add_function(wrap_pyfunction!(center, m)?)?;
    m.add_function(wrap_pyfunction!(periphery, m)?)?;
    m.add_function(wrap_pyfunction!(line_graph, m)?)?;
    m.add_function(wrap_pyfunction!(maximum_matching, m)?)?;
    Ok(())
}
