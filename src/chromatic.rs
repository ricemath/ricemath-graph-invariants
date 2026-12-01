//! The chromatic polynomial and the chromatic number of a graph.
//!
//! Status: implemented. Row `CHROMATIC-POLYNOMIAL` writes this module and its test file `tests/chromatic.rs`, and sets
//! `status: implemented` in `spec/chromatic.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn chromatic_polynomial(g: &Graph) -> IntPoly
//! pub fn chromatic_number(g: &Graph) -> usize
//! ```
//!
//! Output: `P(G, k)` as an `IntPoly` (coefficients from `k^0` up; monic of degree `n`; the graph
//! with no vertex gives 1). `chromatic_number` is the smallest `k >= 0` with `P(G, k) > 0` (0
//! for the graph with no vertex), found by evaluating the polynomial at `k = 0, 1, 2, ...`.
//!
//! Method:
//!
//! ```text
//! P(G) = k^n                         when G has no edge
//! P(G) = k (k-1) ... (k-n+1)         when G is complete
//! P(G) = P(G - e) - P(G / e)         else, e = the first edge of g.edges()
//! ```
//!
//! The crate-internal helpers `Graph::without_edge`, `Graph::contract` and `Graph::edges` give
//! `G - e` and `G / e` (contraction merges parallel edges). Recursion depth is at most the edge
//! count; each frame holds one `Graph` and one `IntPoly` (no allocation). The coefficients of a
//! graph of at most 32 vertices fit `i128`. The cost grows exponentially with the edge count: a
//! graph of 20 edges takes well under a second.

use crate::graph::{Graph, MAX_VERTICES};
use crate::poly::IntPoly;

/// The chromatic polynomial `P(G, k)` of `g` (coefficients of `k^0` upward).
///
/// # Usage
///
/// Use this to count proper colourings for different numbers `k` of colours;
/// use [`chromatic_number`] if you only need the minimum number of colours.
/// `g` is any simple undirected [`Graph`] with 0 to [`MAX_VERTICES`] (32) vertices.
/// The polynomial is monic of degree `g.order()`; the graph with no vertex gives `1`.
/// Coefficients are in ascending powers. Evaluate at a nonnegative integer `k`
/// to count colourings. Cost grows exponentially with the edge count;
/// the spec fixtures have at most 10 vertices and 20 edges.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, chromatic_polynomial};
///
/// let g = Graph::complete(3).unwrap();
/// let p = chromatic_polynomial(&g);
/// assert_eq!(p.coefficients(), &[0, 2, -3, 1]);
/// ```
///
/// # See also
///
/// - [`chromatic_number`]: the minimum number of colours.
/// - [`tutte_polynomial`](crate::tutte_polynomial): a two-variable polynomial related to colouring.
#[must_use]
pub fn chromatic_polynomial(g: &Graph) -> IntPoly {
    let n = g.order();
    if g.size() == 0 {
        return power_poly(n);
    }
    if is_complete(g) {
        return falling(n);
    }
    let Some([u, v]) = g.edges().next() else {
        return power_poly(n);
    };
    let deleted = chromatic_polynomial(&g.without_edge(u, v));
    let contracted = chromatic_polynomial(&g.contract(u, v));
    sub_poly(&deleted, &contracted)
}

/// The chromatic number of `g`: the smallest `k >= 0` with `P(G, k) > 0`.
///
/// # Usage
///
/// Use this for the minimum number of colours in a proper vertex colouring;
/// use [`chromatic_polynomial`] to count colourings for a chosen number of colours.
/// `g` is any simple undirected [`Graph`] with 0 to [`MAX_VERTICES`] (32) vertices.
/// The graph with no vertex gives `0`; every other graph gives 1 to `g.order()`,
/// even if it has no edges. This computes the chromatic polynomial internally,
/// so cost grows exponentially with the edge count; the spec fixtures have
/// at most 10 vertices and 20 edges.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, chromatic_number};
///
/// let g = Graph::cycle(5).unwrap();
/// assert_eq!(chromatic_number(&g), 3);
/// ```
///
/// # See also
///
/// - [`chromatic_polynomial`]: counts proper colourings as a polynomial.
/// - [`clique_number`](crate::clique_number): a lower bound from the largest clique.
#[must_use]
pub fn chromatic_number(g: &Graph) -> usize {
    let p = chromatic_polynomial(g);
    let n = g.order();
    for k in 0..=n {
        let Ok(x) = i128::try_from(k) else {
            break;
        };
        if p.evaluate(x).is_ok_and(|value| value > 0) {
            return k;
        }
    }
    n
}

/// The polynomial `k^n` (the constant 1 when `n` is 0).
fn power_poly(n: usize) -> IntPoly {
    let mut p = IntPoly::zero();
    p.set(n, 1);
    p
}

/// True when every pair of distinct vertices is an edge.
fn is_complete(g: &Graph) -> bool {
    let n = g.order();
    let Some(need) = n.checked_sub(1) else {
        return true;
    };
    (0..n).all(|v| g.degree(v) == need)
}

/// The falling factorial `k (k - 1) ... (k - n + 1)` (1 when `n` is 0).
fn falling(n: usize) -> IntPoly {
    let mut cur = [0_i128; MAX_VERTICES + 1];
    if let Some(slot) = cur.first_mut() {
        *slot = 1;
    }
    for step in 0..n {
        // `step` is at most 31, so it fits `i128` and `step + 1` fits the coefficient index.
        let c = i128::try_from(step).unwrap_or(0);
        let mut nxt = [0_i128; MAX_VERTICES + 1];
        for k in 0..=(step + 1) {
            let shifted = k
                .checked_sub(1)
                .and_then(|j| cur.get(j).copied())
                .unwrap_or(0);
            let scaled = cur.get(k).copied().unwrap_or(0).checked_mul(c).unwrap_or(0);
            if let Some(slot) = nxt.get_mut(k) {
                // Partial falling factorials on at most 32 vertices fit `i128`.
                *slot = shifted.checked_sub(scaled).unwrap_or(0);
            }
        }
        cur = nxt;
    }
    let mut p = IntPoly::zero();
    for (k, &coeff) in cur.iter().enumerate().take(n.saturating_add(1)) {
        p.set(k, coeff);
    }
    p
}

/// `a - b`. Both polynomials are chromatic polynomials, so each coefficient fits `i128`.
fn sub_poly(a: &IntPoly, b: &IntPoly) -> IntPoly {
    let mut out = IntPoly::zero();
    let last = a.degree().max(b.degree());
    for k in 0..=last {
        let diff = a.coefficient(k).checked_sub(b.coefficient(k)).unwrap_or(0);
        out.set(k, diff);
    }
    out
}
