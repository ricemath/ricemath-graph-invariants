//! The matching polynomial and the number of perfect matchings of a graph.
//!
//! Status: implemented. Row `MATCHING-POLYNOMIAL` writes this module and its test file `tests/matching.rs`, and sets
//! `status: implemented` in `spec/matching.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn matching_polynomial(g: &Graph) -> IntPoly
//! pub fn perfect_matching_count(g: &Graph) -> u128
//! ```
//!
//! Output: `matching_polynomial` gives `mu(G, x) = sum_k (-1)^k m_k x^(n - 2k)`, `m_k` the number of
//! matchings of `k` edges (an `IntPoly`, coefficients from `x^0` up, monic of degree `n`; the
//! graph with no vertex gives 1). `perfect_matching_count` gives `m_(n/2)` for even `n` and 0
//! for odd `n` (1 for the graph with no vertex).
//!
//! Method (vertex sets as `u32` bitsets; `g.neighbors(v)` gives the neighbours):
//!
//! ```text
//! mu(S) = x mu(S - v) - sum over u in N(v) & S of mu(S - v - u),  mu(empty) = 1,  v = lowest of S
//! pm(S) = sum over u in N(v) & S of pm(S - v - u),                pm(empty) = 1,  v = lowest of S
//! ```
//!
//! Recursion depth is at most `n`; each frame holds one `IntPoly` (no allocation). The
//! coefficients fit `i128` and the perfect matching count fits `u128` for 32 vertices.

use crate::Graph;
use crate::graph::{bit, lowest};
use crate::poly::IntPoly;

/// The matching polynomial `sum_k (-1)^k m_k x^(n - 2k)`, where `m_k` counts
/// matchings of `k` edges. Every graph representable by [`Graph`] is accepted.
/// The graph with no vertices gives 1. Uses exponential-time vertex recursion
/// with stack storage only; all coefficients fit `i128` for at most 32 vertices.
///
/// # Example
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching::matching_polynomial};
/// let g = Graph::path(3).unwrap();
/// assert_eq!(matching_polynomial(&g).coefficients(), &[0, -2, 0, 1]);
/// ```
#[must_use]
pub fn matching_polynomial(g: &Graph) -> IntPoly {
    polynomial_on(g, g.vertex_set())
}

fn polynomial_on(g: &Graph, set: u32) -> IntPoly {
    let mut result = IntPoly::zero();
    if set == 0 {
        result.set(0, 1);
        return result;
    }
    let v = lowest(set);
    let rest = set & !bit(v);
    let single = polynomial_on(g, rest);
    for (degree, &coefficient) in single.coefficients().iter().enumerate() {
        result.set(degree + 1, coefficient);
    }
    let mut neighbors = g.neighbors(v) & rest;
    while neighbors != 0 {
        let u = lowest(neighbors);
        neighbors &= !bit(u);
        let paired = polynomial_on(g, rest & !bit(u));
        for (degree, &coefficient) in paired.coefficients().iter().enumerate() {
            // Terms at a fixed degree have the same sign after subtraction.
            // Each partial sum counts distinct matchings, bounded by 32! < 2^118.
            result.set(degree, result.coefficient(degree) - coefficient);
        }
    }
    result
}

/// The number of perfect matchings of a graph. Every graph representable by
/// [`Graph`] is accepted. Odd orders give 0; the graph with no vertices gives 1.
/// Uses exponential-time vertex recursion with stack storage only. The count
/// fits `u128` for at most 32 vertices.
///
/// # Example
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching::perfect_matching_count};
/// assert_eq!(perfect_matching_count(&Graph::complete(4).unwrap()), 3);
/// ```
#[must_use]
pub fn perfect_matching_count(g: &Graph) -> u128 {
    if g.order() % 2 != 0 {
        return 0;
    }
    perfect_on(g, g.vertex_set())
}

fn perfect_on(g: &Graph, set: u32) -> u128 {
    if set == 0 {
        return 1;
    }
    let v = lowest(set);
    let rest = set & !bit(v);
    let mut neighbors = g.neighbors(v) & rest;
    let mut count = 0;
    while neighbors != 0 {
        let u = lowest(neighbors);
        neighbors &= !bit(u);
        // These disjoint choices count at most 32! < 2^118 matchings in total.
        count += perfect_on(g, rest & !bit(u));
    }
    count
}
