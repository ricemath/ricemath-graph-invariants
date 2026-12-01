//! The independence and clique polynomials and numbers of a graph.
//!
//! Status: implemented. Row `INDEPENDENCE-AND-CLIQUE-POLYNOMIALS` writes this module and its test file `tests/independence.rs`, and sets
//! `status: implemented` in `spec/independence.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn independence_polynomial(g: &Graph) -> IntPoly
//! pub fn clique_polynomial(g: &Graph) -> IntPoly
//! pub fn independence_number(g: &Graph) -> usize
//! pub fn clique_number(g: &Graph) -> usize
//! ```
//!
//! Output: `independence_polynomial` gives `I(G, x) = sum_k i_k x^k`, `i_k` the number of independent
//! sets of `k` vertices (`i_0 = 1`); `clique_polynomial` the same count for cliques (the
//! independence polynomial of `g.complement()`); `independence_number` and `clique_number` are
//! the degrees of these polynomials (0 for the graph with no vertex).
//!
//! Method (vertex sets as `u32` bitsets):
//!
//! ```text
//! I(S) = I(S - v) + x I(S - v - N(v)),  I(empty) = 1,  v = lowest of S
//! ```
//!
//! Recursion depth is at most `n`; each frame holds one `IntPoly` (no allocation). The numbers
//! may come from the polynomials (`IntPoly::degree`).

use crate::graph::{Graph, MAX_VERTICES, bit, lowest};
use crate::poly::IntPoly;

/// The constant polynomial `1` (the empty independent set).
fn constant_one() -> IntPoly {
    let mut polynomial = IntPoly::zero();
    polynomial.set(0, 1);
    polynomial
}

/// `a + x b`.
///
/// Each coefficient of a graph on at most 32 vertices is at most `C(32, 16)`, so the checked
/// sum fits in `i128`.
fn add_times_x(a: &IntPoly, b: &IntPoly) -> IntPoly {
    let mut out = IntPoly::zero();
    let last = a
        .degree()
        .max(b.degree().saturating_add(1))
        .min(MAX_VERTICES);
    for k in 0..=last {
        let shifted = k.checked_sub(1).map_or(0, |j| b.coefficient(j));
        let sum = a.coefficient(k).checked_add(shifted).unwrap_or(0);
        out.set(k, sum);
    }
    out
}

/// The independence polynomial of the induced subgraph on the vertex bitset `set`.
fn independence_of(g: &Graph, set: u32) -> IntPoly {
    if set == 0 {
        return constant_one();
    }
    let v = lowest(set);
    let rest = set & !bit(v);
    // Vertices outside `set` are already clear, so this is `S - v - N(v)`.
    let far = set & !(bit(v) | g.neighbors(v));
    let skip_v = independence_of(g, rest);
    // `v` has no neighbour in `set`: both branches are `S - v`.
    if far == rest {
        return add_times_x(&skip_v, &skip_v);
    }
    let take_v = independence_of(g, far);
    add_times_x(&skip_v, &take_v)
}

/// The independence polynomial `I(G, x) = sum_k i_k x^k` of `g`.
///
/// `i_k` is the number of independent sets of `k` vertices and `i_0 = 1` (the empty set).
/// The graph with no vertex has the polynomial `1`. Every [`Graph`] is accepted, including
/// the graph with no vertex and a graph that is not connected: a [`Graph`] already has at
/// most [`MAX_VERTICES`] vertices, and every coefficient fits in `i128`.
///
/// The value is the vertex recursion `I(S) = I(S - v) + x I(S - v - N(v))` on bitsets,
/// `v` the lowest vertex of `S`, with `I(empty) = 1`. The cost is exponential in the order.
///
/// # Usage
///
/// Use this to count independent vertex sets by size; use [`independence_number`]
/// for only the largest size. `g` may be any simple undirected graph on 0 to 32
/// vertices, including disconnected graphs. Coefficients are exact `i128` counts
/// of all independent sets, not only maximal ones. The constant term counts the
/// empty set. The recursion has exponential cost.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, independence_polynomial};
/// let g = Graph::complete(3).unwrap();
/// let p = independence_polynomial(&g);
/// assert_eq!(p.coefficients(), &[1, 3]);
/// ```
///
/// # See also
///
/// [`independence_number`] gives the largest independent set size.
/// [`clique_polynomial`] counts pairwise adjacent vertex sets instead.
#[must_use]
pub fn independence_polynomial(g: &Graph) -> IntPoly {
    independence_of(g, g.vertex_set())
}

/// The clique polynomial of `g`: the independence polynomial of the complement of `g`.
///
/// The coefficient of `x^k` is the number of cliques of `k` vertices. The graph with no
/// vertex has the polynomial `1`. Every [`Graph`] is accepted (the same input rule as
/// [`independence_polynomial`]).
///
/// # Usage
///
/// Use this to count cliques by vertex count; use [`clique_number`] for only the
/// largest size. `g` may be any simple undirected graph on 0 to 32 vertices,
/// including disconnected graphs. Coefficients are exact `i128` counts of all
/// cliques, not only maximal cliques. The empty clique contributes the constant
/// term `1`. The recursion has exponential cost.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, clique_polynomial};
/// let g = Graph::complete(3).unwrap();
/// let p = clique_polynomial(&g);
/// assert_eq!(p.coefficients(), &[1, 3, 3, 1]);
/// ```
///
/// # See also
///
/// [`clique_number`] gives the largest clique size.
/// [`independence_polynomial`] counts vertex sets with no internal edges.
#[must_use]
pub fn clique_polynomial(g: &Graph) -> IntPoly {
    let complement = g.complement();
    independence_polynomial(&complement)
}

/// The independence number of `g`: the degree of [`independence_polynomial`].
///
/// This is the number of vertices in a largest independent set, and `0` for the graph with
/// no vertex. Every [`Graph`] is accepted (the same input rule as [`independence_polynomial`]).
///
/// # Usage
///
/// Use this for the largest number of mutually nonadjacent vertices; use
/// [`independence_polynomial`] for counts at every size. `g` may be any simple
/// undirected graph on 0 to 32 vertices, including disconnected graphs. The
/// result counts vertices, not independent sets; no vertices gives `0`.
/// Computing the polynomial has exponential cost.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, independence_number};
/// let g = Graph::complete(3).unwrap();
/// let n = independence_number(&g);
/// assert_eq!(n, 1);
/// ```
///
/// # See also
///
/// [`independence_polynomial`] counts independent sets by size.
/// [`clique_number`] gives the largest pairwise adjacent vertex set size.
#[must_use]
pub fn independence_number(g: &Graph) -> usize {
    independence_polynomial(g).degree()
}

/// The clique number of `g`: the degree of [`clique_polynomial`].
///
/// This is the number of vertices in a largest clique, and `0` for the graph with no vertex.
/// Every [`Graph`] is accepted (the same input rule as [`independence_polynomial`]).
///
/// # Usage
///
/// Use this for the largest number of pairwise adjacent vertices; use
/// [`clique_polynomial`] for counts at every size. `g` may be any simple
/// undirected graph on 0 to 32 vertices, including disconnected graphs. The
/// result counts vertices, not cliques; no vertices gives `0`.
/// Computing the polynomial has exponential cost.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, clique_number};
/// let g = Graph::complete(3).unwrap();
/// let n = clique_number(&g);
/// assert_eq!(n, 3);
/// ```
///
/// # See also
///
/// [`clique_polynomial`] counts cliques by size.
/// [`independence_number`] gives the largest vertex set with no internal edges.
#[must_use]
pub fn clique_number(g: &Graph) -> usize {
    clique_polynomial(g).degree()
}
