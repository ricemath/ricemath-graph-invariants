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

use crate::error::{invalid, no_value};
use crate::graph::{bit, lowest};
use crate::poly::IntPoly;
use crate::{Error, Graph};

/// Counts the matchings of each size of a graph and gives them as one polynomial. Use it
/// for pairing problems, such as pairing workers with tasks.
///
/// The matching polynomial `sum_k (-1)^k m_k x^(n - 2k)`, where `m_k` counts
/// matchings of `k` edges. Every graph representable by [`Graph`] is accepted.
/// The graph with no vertices gives 1. Uses exponential-time vertex recursion
/// with stack storage only; all coefficients fit `i128` for at most 32 vertices.
///
/// # Usage
///
/// Use this to encode matching counts by edge count; use [`perfect_matching_count`]
/// if only matchings covering every vertex matter. `g` may be any simple
/// undirected graph on 0 to 32 vertices, including empty and disconnected graphs.
/// Coefficients are exact `i128` values, stored from `x^0` upward. A `k`-edge
/// matching contributes at degree `n - 2k` with sign `(-1)^k`, not at degree `k`.
/// The recursion has exponential cost.
///
/// # Citation
///
/// Citation status from `spec/matching.yaml` (copied; `read: none` means no source text was read):
/// - Godsil, C. D., Algebraic Combinatorics (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/matching.md#matching_polynomial`
/// - Godsil, Algebraic Combinatorics: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching_polynomial};
/// let g = Graph::path(3).unwrap();
/// assert_eq!(matching_polynomial(&g).coefficients(), &[0, -2, 0, 1]);
/// ```
///
/// # How it fits
///
/// See [matching polynomial](https://en.wikipedia.org/wiki/Matching_polynomial). Call
/// [`perfect_matching_count`] when only the pairings that cover every vertex matter. For a
/// graph with no cycle, [`characteristic_polynomial`](crate::characteristic_polynomial)
/// gives the same polynomial.
///
/// # See also
///
/// [`perfect_matching_count`] counts matchings that cover every vertex.
/// [`characteristic_polynomial`](crate::characteristic_polynomial) agrees for forests,
/// but need not agree for graphs with cycles.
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

/// Tells you how many ways you can pair all vertices of a graph so that each vertex is in
/// one pair. It gives 0 when no such pairing exists.
///
/// The number of perfect matchings of a graph. Every graph representable by
/// [`Graph`] is accepted. Odd orders give 0; the graph with no vertices gives 1.
/// Uses exponential-time vertex recursion with stack storage only. The count
/// fits `u128` for at most 32 vertices.
///
/// # Usage
///
/// Use this for the exact `u128` count of matchings covering every vertex once;
/// use [`matching_polynomial`] for matchings of all sizes. `g` may be any simple
/// undirected graph on 0 to 32 vertices, including disconnected graphs. An odd
/// vertex count gives `0`, while no vertices gives `1` for the empty matching.
/// This counts matchings, not matched edges; recursion has exponential cost.
///
/// # Citation
///
/// Citation status from `spec/matching.yaml` (copied; `read: none` means no source text was read):
/// - Godsil, C. D., Algebraic Combinatorics (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/matching.md#perfect_matching_count`
/// - Godsil, Algebraic Combinatorics: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, perfect_matching_count};
/// assert_eq!(perfect_matching_count(&Graph::complete(4).unwrap()), 3);
/// ```
///
/// # How it fits
///
/// See [matching](https://en.wikipedia.org/wiki/Matching_(graph_theory)). Call
/// [`matching_polynomial`] for the matchings of every size.
///
/// # See also
///
/// [`matching_polynomial`] encodes counts of matchings of all sizes.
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

/// The size of a maximum matching.
///
/// # Usage
///
/// `g` may be any graph on 0 to 32 vertices. Exponential-time recursion on
/// vertex bitsets; no allocation.
///
/// # Citation
///
/// Citation status from `spec/matching_more.yaml` (copied; `read: none` means no source text was read):
/// - Lovasz, L. and Plummer, M. D., Matching Theory (book; unresolved: not listed in PROVENANCE.md, not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/matching.md#matching_number`
/// - Lovasz and Plummer, Matching Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching::matching_number};
/// assert_eq!(matching_number(&Graph::path(5).unwrap()), 2);
/// ```
///
/// # See also
///
/// [`maximum_matching`] writes one; [`hosoya_index`] counts all matchings.
#[must_use]
pub fn matching_number(g: &Graph) -> usize {
    nu_on(g, g.vertex_set())
}

fn nu_on(g: &Graph, set: u32) -> usize {
    if set == 0 {
        return 0;
    }
    let v = lowest(set);
    let rest = set & !bit(v);
    let bound = (set.count_ones() as usize) / 2;
    let mut best = 0;
    let mut neighbors = g.neighbors(v) & rest;
    while neighbors != 0 && best < bound {
        let u = lowest(neighbors);
        neighbors &= !bit(u);
        best = best.max(1 + nu_on(g, rest & !bit(u)));
    }
    if best < bound {
        best = best.max(nu_on(g, rest));
    }
    best
}

/// Writes a maximum matching to `out` as pairs `[u, v]` with `u < v` and
/// returns its size.
///
/// # Usage
///
/// `out` must hold at least `g.order() / 2` pairs. Entries past the returned
/// size are left unchanged. Exponential time, no allocation.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `out` when `out` is shorter than `g.order() / 2`.
///
/// # Citation
///
/// Citation status from `spec/matching_more.yaml` (copied; `read: none` means no source text was read):
/// - Lovasz, L. and Plummer, M. D., Matching Theory (book; unresolved: not listed in PROVENANCE.md, not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/matching.md#maximum_matching`
/// - Lovasz and Plummer, Matching Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching::maximum_matching};
/// let mut out = [[0; 2]; 2];
/// assert_eq!(maximum_matching(&Graph::path(4).unwrap(), &mut out), Ok(2));
/// ```
///
/// # See also
///
/// [`matching_number`] gives the size only.
pub fn maximum_matching(g: &Graph, out: &mut [[usize; 2]]) -> Result<usize, Error> {
    if out.len() < g.order() / 2 {
        return Err(invalid("out", "must hold at least order / 2 pairs"));
    }
    let mut set = g.vertex_set();
    let mut target = nu_on(g, set);
    let mut count = 0;
    let mut slots = out.iter_mut();
    while target > 0 {
        let v = lowest(set);
        let rest = set & !bit(v);
        if nu_on(g, rest) == target {
            set = rest;
            continue;
        }
        let mut neighbors = g.neighbors(v) & rest;
        while neighbors != 0 {
            let u = lowest(neighbors);
            neighbors &= !bit(u);
            if 1 + nu_on(g, rest & !bit(u)) == target {
                if let Some(slot) = slots.next() {
                    *slot = [v, u];
                }
                count += 1;
                target -= 1;
                set = rest & !bit(u);
                break;
            }
        }
    }
    Ok(count)
}

/// The number of matchings of a graph, the empty matching included.
///
/// # Usage
///
/// Sum of the absolute values of the coefficients of [`matching_polynomial`].
/// Fits `u128` for at most 32 vertices.
///
/// # Citation
///
/// Citation status from `spec/matching_more.yaml` (copied; `read: none` means no source text was read):
/// - Lovasz, L. and Plummer, M. D., Matching Theory (book; unresolved: not listed in PROVENANCE.md, not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/matching.md#hosoya_index`
/// - Lovasz and Plummer, Matching Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching::hosoya_index};
/// assert_eq!(hosoya_index(&Graph::path(4).unwrap()), 5);
/// ```
///
/// # See also
///
/// [`matching_polynomial`] splits the count by size.
#[must_use]
pub fn hosoya_index(g: &Graph) -> u128 {
    matching_polynomial(g)
        .coefficients()
        .iter()
        .map(|c| c.unsigned_abs())
        .sum()
}

/// The least number of edges that cover every vertex.
///
/// # Usage
///
/// Gallai: `n - matching_number`. No vertices gives 0.
///
/// # Errors
///
/// [`Error::NoValue`] when a vertex is isolated.
///
/// # Citation
///
/// Citation status from `spec/matching_more.yaml` (copied; `read: none` means no source text was read):
/// - Lovasz, L. and Plummer, M. D., Matching Theory (book; unresolved: not listed in PROVENANCE.md, not read); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/matching.md#edge_cover_number`
/// - Lovasz and Plummer, Matching Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `usize`, `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, matching::edge_cover_number};
/// assert_eq!(edge_cover_number(&Graph::path(4).unwrap()), Ok(2));
/// ```
///
/// # See also
///
/// [`matching_number`] gives the matching size used by Gallai.
pub fn edge_cover_number(g: &Graph) -> Result<usize, Error> {
    if (0..g.order()).any(|v| g.degree(v) == 0) {
        return Err(no_value(
            "a graph with an isolated vertex has no edge cover",
        ));
    }
    Ok(g.order() - matching_number(g))
}
