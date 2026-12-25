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
//! for the graph with no vertex), found by testing colourability at `k = 0, 1, 2, ...`.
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

use crate::error::{Error, invalid, overflow};
use crate::graph::{Graph, MAX_VERTICES, bit};
use crate::poly::IntPoly;

/// Tells you, for each number of colours, how many proper colourings a graph has. Use it
/// for timetable and map-colour questions.
///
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
/// # Citation
///
/// Citation status from `spec/chromatic.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Tutte, W. T., A contribution to the theory of chromatic polynomials (1954; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/chromatic.md#chromatic_polynomial`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
/// - Tutte (1954), A contribution to the theory of chromatic polynomials: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `usize`;
/// no floating point and no caller float type `T`.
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
/// # How it fits
///
/// The method is [deletion and
/// contraction](https://en.wikipedia.org/wiki/Chromatic_polynomial#Deletion%E2%80%93contraction)
/// of edges. Call [`chromatic_number`] when you need only the fewest colours.
/// [`tutte_polynomial`](crate::tutte_polynomial) holds this polynomial and many other
/// counts.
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

/// Tells you the fewest colours that colour a graph properly, so that joined vertices
/// differ. Use it to find how many time slots or radio channels you need.
///
/// The chromatic number of `g`: the smallest `k >= 0` with `P(G, k) > 0`.
///
/// # Usage
///
/// Use this for the minimum number of colours in a proper vertex colouring;
/// use [`chromatic_polynomial`] to count colourings for a chosen number of colours.
/// `g` is any simple undirected [`Graph`] with 0 to [`MAX_VERTICES`] (32) vertices.
/// The graph with no vertex gives `0`; every other graph gives 1 to `g.order()`,
/// even if it has no edges. Backtracking tests colourability with saturation ordering
/// and colour symmetry removed. Cost is exponential in the vertex count in the
/// worst case; storage is fixed and no polynomial evaluation can overflow.
///
/// # Citation
///
/// Citation status from `spec/chromatic.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Tutte, W. T., A contribution to the theory of chromatic polynomials (1954; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/chromatic.md#chromatic_number`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `usize`;
/// no floating point and no caller float type `T`.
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
/// # How it fits
///
/// The method is a search with [backtracking](https://en.wikipedia.org/wiki/Backtracking).
/// [`clique_number`](crate::clique_number) gives a lower bound. Call
/// [`chromatic_polynomial`] to count the colourings for each number of colours.
///
/// # See also
///
/// - [`chromatic_polynomial`]: counts proper colourings as a polynomial.
/// - [`clique_number`](crate::clique_number): a lower bound from the largest clique.
#[must_use]
pub fn chromatic_number(g: &Graph) -> usize {
    (0..=g.order())
        .find(|&k| colourable(g, k, &mut [0; MAX_VERTICES], 0))
        .unwrap_or(g.order())
}

/// Test colourability with colour symmetry removed and saturation vertex ordering.
fn colourable(g: &Graph, k: usize, classes: &mut [u32; MAX_VERTICES], used: usize) -> bool {
    let occupied = classes.iter().fold(0, |a, &b| a | b);
    let vertex = (0..g.order())
        .filter(|&v| occupied & bit(v) == 0)
        .max_by_key(|&v| {
            (
                classes.iter().filter(|&&c| c & g.neighbors(v) != 0).count(),
                g.degree(v),
            )
        });
    let Some(v) = vertex else {
        return true;
    };
    for c in 0..k.min(used + 1) {
        if classes.get(c).is_some_and(|&set| set & g.neighbors(v) == 0) {
            if let Some(set) = classes.get_mut(c) {
                *set |= bit(v);
            }
            if colourable(g, k, classes, used.max(c + 1)) {
                return true;
            }
            if let Some(set) = classes.get_mut(c) {
                *set &= !bit(v);
            }
        }
    }
    false
}

/// Build the line graph, with vertices in [`Graph::edges`] order.
///
/// # Usage
///
/// Two output vertices are adjacent exactly when their input edges share an end.
/// Cost is quadratic in the edge count; storage is fixed and no allocation is used.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `g` when more than 32 edges exist.
///
/// # Citation
///
/// Citation status from `spec/chromatic_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/chromatic.md#line_graph`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `Graph`, `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, chromatic::line_graph};
/// assert_eq!(line_graph(&Graph::path(3).unwrap()), Graph::path(2));
/// ```
///
/// # See also
///
/// - [`chromatic_index`]: a related graph colouring invariant.
pub fn line_graph(g: &Graph) -> Result<Graph, Error> {
    if g.size() > MAX_VERTICES {
        return Err(invalid("g", "the line graph exceeds MAX_VERTICES"));
    }
    let mut out = Graph::empty(g.size())?;
    for (i, [u, v]) in g.edges().enumerate() {
        for (j, [a, b]) in g.edges().enumerate().skip(i + 1) {
            if u == a || u == b || v == a || v == b {
                out = out.with_edge(i, j);
            }
        }
    }
    Ok(out)
}

/// The minimum number of colours for a proper edge colouring.
///
/// # Usage
///
/// Computes [`chromatic_number`] of [`line_graph`]; the empty edge set gives zero.
/// Exact search has exponential worst-case cost in the edge count.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `g` when more than 32 edges exist.
///
/// # Citation
///
/// Citation status from `spec/chromatic_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/chromatic.md#chromatic_index`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `Graph`, `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, chromatic::chromatic_index};
/// assert_eq!(chromatic_index(&Graph::cycle(5).unwrap()), Ok(3));
/// ```
///
/// # See also
///
/// - [`line_graph`]: a related graph colouring invariant.
pub fn chromatic_index(g: &Graph) -> Result<usize, Error> {
    Ok(chromatic_number(&line_graph(g)?))
}

/// The number of acyclic orientations, `|P(G, -1)|`.
///
/// # Usage
///
/// Evaluates [`chromatic_polynomial`]; cost grows exponentially with the edge count.
/// An edgeless graph, including the null graph, has one orientation.
///
/// # Errors
///
/// Returns [`Error::NoValue`] if evaluation or the absolute value overflows.
///
/// # Citation
///
/// Citation status from `spec/chromatic_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/chromatic.md#acyclic_orientation_count`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Bondy and Murty; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `Graph`, `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, chromatic::acyclic_orientation_count};
/// assert_eq!(acyclic_orientation_count(&Graph::complete(3).unwrap()), Ok(6));
/// ```
///
/// # See also
///
/// - [`proper_colouring_count`]: a related graph colouring invariant.
pub fn acyclic_orientation_count(g: &Graph) -> Result<u128, Error> {
    let value = chromatic_polynomial(g).evaluate(-1)?;
    u128::try_from(value.checked_abs().ok_or_else(overflow)?).map_err(|_| overflow())
}

/// The number `P(G, k)` of proper colourings with `k` labelled colours.
///
/// # Usage
///
/// Evaluates [`chromatic_polynomial`]; cost grows exponentially with the edge count.
/// Zero colours give one colouring only for the graph with no vertices.
///
/// # Errors
///
/// Returns [`Error::NoValue`] on a negative result or checked evaluation overflow.
///
/// # Citation
///
/// Citation status from `spec/chromatic_more.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/chromatic.md#proper_colouring_count`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `Graph`, `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, chromatic::proper_colouring_count};
/// assert_eq!(proper_colouring_count(&Graph::path(3).unwrap(), 3), Ok(12));
/// ```
///
/// # See also
///
/// - [`acyclic_orientation_count`]: a related graph colouring invariant.
pub fn proper_colouring_count(g: &Graph, k: u32) -> Result<u128, Error> {
    u128::try_from(chromatic_polynomial(g).evaluate(i128::from(k))?).map_err(|_| overflow())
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

#[cfg(test)]
mod tests {
    use super::{colourable, is_complete};
    use crate::Graph;
    use crate::graph::MAX_VERTICES;

    #[test]
    fn colouring_of_the_five_cycle_follows_the_saturation_order() {
        // The cycle 0-2-1-3-4-0. All degrees are 2, so the most saturated vertex is next and
        // the highest label wins a tie: 4, 3, 1, 2, 0. Each takes its lowest free colour,
        // which gives the classes {1, 4}, {2, 3} and {0} as vertex bitsets.
        let g = Graph::from_edges(5, &[[0, 2], [2, 1], [1, 3], [3, 4], [4, 0]]).unwrap();
        let mut classes = [0; MAX_VERTICES];
        assert!(colourable(&g, 3, &mut classes, 0));
        assert_eq!(
            classes.get(..4),
            Some(&[0b1_0010, 0b0_1100, 0b0_0001, 0][..])
        );
    }

    #[test]
    fn is_complete_true_for_complete_and_empty_order() {
        assert!(is_complete(&Graph::complete(4).unwrap()));
        assert!(is_complete(&Graph::complete(1).unwrap()));
        assert!(is_complete(&Graph::complete(0).unwrap()));
    }

    #[test]
    fn is_complete_false_when_an_edge_is_missing() {
        assert!(!is_complete(&Graph::path(3).unwrap()));
        assert!(!is_complete(&Graph::cycle(4).unwrap()));
    }
}
