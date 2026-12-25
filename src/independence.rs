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

/// Counts the independent sets of each size of a graph and gives them as one polynomial.
/// Use it when you pick items that must not touch.
///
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
/// # Citation
///
/// Citation status from `spec/independence.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/independence.md#independence_polynomial`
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
/// use ricemath_graph_invariants::{Graph, independence_polynomial};
/// let g = Graph::complete(3).unwrap();
/// let p = independence_polynomial(&g);
/// assert_eq!(p.coefficients(), &[1, 3]);
/// ```
///
/// # How it fits
///
/// See [independent set](https://en.wikipedia.org/wiki/Independent_set_(graph_theory)).
/// Call [`independence_number`] for only the largest size, and [`clique_polynomial`] for
/// the sets in which every pair is joined.
///
/// # See also
///
/// [`independence_number`] gives the largest independent set size.
/// [`clique_polynomial`] counts pairwise adjacent vertex sets instead.
#[must_use]
pub fn independence_polynomial(g: &Graph) -> IntPoly {
    independence_of(g, g.vertex_set())
}

/// Counts the cliques of each size of a graph and gives them as one polynomial. Use it to
/// study tight groups in a network.
///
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
/// # Citation
///
/// Citation status from `spec/independence.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/independence.md#clique_polynomial`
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
/// use ricemath_graph_invariants::{Graph, clique_polynomial};
/// let g = Graph::complete(3).unwrap();
/// let p = clique_polynomial(&g);
/// assert_eq!(p.coefficients(), &[1, 3, 3, 1]);
/// ```
///
/// # How it fits
///
/// See [clique](https://en.wikipedia.org/wiki/Clique_(graph_theory)). Call
/// [`clique_number`] for only the largest size, and [`independence_polynomial`] for the
/// sets with no edge inside.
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

/// Tells you the size of the largest independent set of a graph. Use it to find the most
/// items you can pick when no two may touch.
///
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
/// # Citation
///
/// Citation status from `spec/independence.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/independence.md#independence_number`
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
/// use ricemath_graph_invariants::{Graph, independence_number};
/// let g = Graph::complete(3).unwrap();
/// let n = independence_number(&g);
/// assert_eq!(n, 1);
/// ```
///
/// # How it fits
///
/// See [independent set](https://en.wikipedia.org/wiki/Independent_set_(graph_theory)).
/// Call [`independence_polynomial`] for the number of sets of each size, and
/// [`clique_number`] for the matching idea with joined vertices.
///
/// # See also
///
/// [`independence_polynomial`] counts independent sets by size.
/// [`clique_number`] gives the largest pairwise adjacent vertex set size.
#[must_use]
pub fn independence_number(g: &Graph) -> usize {
    independence_polynomial(g).degree()
}

/// Tells you the size of the largest clique of a graph. Use it to find the biggest group in
/// which everyone knows everyone.
///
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
/// # Citation
///
/// Citation status from `spec/independence.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/independence.md#clique_number`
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
/// use ricemath_graph_invariants::{Graph, clique_number};
/// let g = Graph::complete(3).unwrap();
/// let n = clique_number(&g);
/// assert_eq!(n, 3);
/// ```
///
/// # How it fits
///
/// See [clique](https://en.wikipedia.org/wiki/Clique_(graph_theory)). Call
/// [`clique_polynomial`] for the number of cliques of each size.
/// [`chromatic_number`](crate::chromatic_number) is never less than this number.
///
/// # See also
///
/// [`clique_polynomial`] counts cliques by size.
/// [`independence_number`] gives the largest vertex set with no internal edges.
#[must_use]
pub fn clique_number(g: &Graph) -> usize {
    clique_polynomial(g).degree()
}

/// Largest order accepted by the domination polynomial and domination number.
pub const MAX_DOMINATION_VERTICES: usize = 24;
fn domination_terms(
    g: &Graph,
    remaining: u32,
    covered: u32,
    sign: i128,
    terms: &mut [i128; MAX_DOMINATION_VERTICES + 1],
) -> Result<(), crate::Error> {
    if remaining == 0 {
        let free = g.order() - usize::try_from(covered.count_ones()).unwrap_or(0);
        if let Some(term) = terms.get_mut(free) {
            *term = term.checked_add(sign).ok_or_else(crate::error::overflow)?;
        }
    } else if covered != g.vertex_set() {
        // When already covered, the remaining signed subsets cancel in pairs.
        let v = lowest(remaining);
        let rest = remaining & !bit(v);
        domination_terms(g, rest, covered, sign, terms)?;
        domination_terms(g, rest, covered | bit(v) ^ g.neighbors(v), -sign, terms)?;
    }
    Ok(())
}
/// The polynomial counting dominating vertex subsets by cardinality.
/// # Usage
/// Use for exact counts: `D(G,x) = sum_{N[S]=V} x^|S|`; no vertices gives `1`.
/// Inclusion-exclusion walks `T` carrying `N[T]`, summing `(-1)^|T| C(n - |N[T]|, k)`.
/// Checked integer arithmetic costs `O(2^n + n^2)` time and `O(n)` stack; no allocation.
/// # Errors
/// [`crate::Error::InvalidInput`] named `g` above [`MAX_DOMINATION_VERTICES`],
/// before computing; checked integer overflow is [`crate::Error::NoValue`].
/// # Citation
///
/// Citation status from `spec/domination.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/independence.md#domination_polynomial`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `usize`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, independence::domination_polynomial};
/// assert_eq!(domination_polynomial(&Graph::path(2).unwrap()).unwrap().coefficients(), &[0, 2, 1]);
/// ```
/// # See also
/// [`domination_number`] gives the least size counted.
pub fn domination_polynomial(g: &Graph) -> Result<IntPoly, crate::Error> {
    if g.order() > MAX_DOMINATION_VERTICES {
        return Err(crate::error::invalid(
            "g",
            "order exceeds MAX_DOMINATION_VERTICES",
        ));
    }
    let mut terms = [0_i128; MAX_DOMINATION_VERTICES + 1];
    domination_terms(g, g.vertex_set(), 0, 1, &mut terms)?;
    let mut out = IntPoly::zero();
    for (m, term) in terms.into_iter().enumerate().take(g.order() + 1) {
        let mut choose = 1_i128;
        for k in 0..=m {
            let value = term
                .checked_mul(choose)
                .ok_or_else(crate::error::overflow)?;
            out.set(
                k,
                out.coefficient(k)
                    .checked_add(value)
                    .ok_or_else(crate::error::overflow)?,
            );
            choose = choose
                .checked_mul(i128::try_from(m - k).unwrap_or(0))
                .ok_or_else(crate::error::overflow)?
                / i128::try_from(k + 1).unwrap_or(1);
        }
    }
    Ok(out)
}
/// The least size of a dominating set (zero for no vertices).
/// # Usage
/// First positive coefficient of [`domination_polynomial`]; same time and stack cost.
/// # Errors
/// [`crate::Error::InvalidInput`] named `g` above [`MAX_DOMINATION_VERTICES`];
/// [`crate::Error::NoValue`] on checked integer overflow.
/// # Citation
///
/// Citation status from `spec/domination.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/independence.md#domination_number`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `usize`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, independence::domination_number};
/// assert_eq!(domination_number(&Graph::path(4).unwrap()), Ok(2));
/// ```
/// # See also
/// [`independent_domination_number`] requires the set to be independent too.
pub fn domination_number(g: &Graph) -> Result<usize, crate::Error> {
    Ok(domination_polynomial(g)?
        .coefficients()
        .iter()
        .position(|&c| c > 0)
        .unwrap_or(0))
}
fn independent_dominating(g: &Graph, available: u32, undominated: u32) -> usize {
    if undominated == 0 {
        return 0;
    }
    if available == 0 {
        return g.order() + 1;
    }
    let v = lowest(available);
    let rest = available & !bit(v);
    let closed = bit(v) | g.neighbors(v);
    let take = 1 + independent_dominating(g, available & !closed, undominated & !closed);
    if undominated & bit(v) != 0 && g.neighbors(v) & rest == 0 {
        return take;
    }
    take.min(independent_dominating(g, rest, undominated))
}
/// The least cardinality of a maximal independent vertex set.
/// # Usage
/// Vertex recursion tracks available and undominated vertices: `O(2^n)` time, `O(n)` stack.
/// Every graph is accepted; no vertices gives zero.
/// # Errors
/// None; every finite graph has a maximal independent set.
/// # Citation
///
/// Citation status from `spec/domination.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/independence.md#independent_domination_number`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
/// - Gap: no source was read (read: none); the method is named in Bondy and Murty; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `usize`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, independence::independent_domination_number};
/// assert_eq!(independent_domination_number(&Graph::path(3).unwrap()), 1);
/// ```
/// # See also
/// [`domination_number`] and [`independence_number`] bound this number.
#[must_use]
pub fn independent_domination_number(g: &Graph) -> usize {
    independent_dominating(g, g.vertex_set(), g.vertex_set())
}
/// The least cardinality of a vertex set meeting every edge.
/// # Usage
/// Every graph is accepted; no vertices gives zero. Computes `n - alpha(G)`
/// using [`independence_number`], with exponential time and linear stack space.
/// # Errors
/// None; every graph has a vertex cover.
/// # Citation
///
/// Citation status from `spec/domination.yaml` (copied; `read: none` means no source text was read):
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/independence.md#vertex_cover_number`
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`, `usize`;
/// no floating point and no caller float type `T`.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, independence::vertex_cover_number};
/// assert_eq!(vertex_cover_number(&Graph::path(3).unwrap()), 1);
/// ```
/// # See also
/// [`independence_number`] gives the size of its independent complement.
#[must_use]
pub fn vertex_cover_number(g: &Graph) -> usize {
    g.order() - independence_number(g)
}

#[cfg(test)]
mod mutation_tests {
    use super::independent_dominating;
    use crate::graph::Graph;

    #[test]
    fn impossible_partial_domination_has_a_strict_upper_sentinel() {
        let g = Graph::empty(3).unwrap();
        assert_eq!(independent_dominating(&g, 0, 1), 4);
        assert_eq!(independent_dominating(&g, 0, 0), 0);
    }
}
