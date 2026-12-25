//! The Tutte polynomial of a graph with at most `MAX_TUTTE_EDGES` edges.
//!
//! Status: implemented. Row `TUTTE-POLYNOMIAL` writes this module and its test file `tests/tutte.rs`, and sets
//! `status: implemented` in `spec/tutte.yaml`.
//!
//! The function (the signature stays as specified; the spec file holds the formula,
//! the input rules, the citations and the routes):
//!
//! ```text
//! pub fn tutte_polynomial(g: &Graph) -> Result<TuttePoly, Error>
//! ```
//!
//! Inputs: `g.size() <= MAX_TUTTE_EDGES` (24), else `Error::InvalidInput` with the name `"g"`.
//! Output: a `TuttePoly` with `T(x, y) = sum t_ij x^i y^j` (the coefficients are counts); the
//! graph with no edge gives 1.
//!
//! Method: deletion-contraction on a multigraph that this module keeps as a stack array of at
//! most 24 edges `[(u8, u8); MAX_TUTTE_EDGES]` with a length (loops `(v, v)` and repeated
//! edges allowed):
//!
//! ```text
//! T(no edge)  = 1
//! e a loop:     T(G) = y T(G - e)
//! e a bridge:   T(G) = x T(G / e)     (removing one copy of e separates its ends)
//! else:         T(G) = T(G - e) + T(G / e)
//! ```
//!
//! `G / e` replaces every end `v` of the other edges by `u` (the edge `(u, v)` itself goes; its
//! parallel copies become loops). Add terms with `TuttePoly::add` (crate-internal); multiply by
//! `x` or `y` by shifting the exponents. The coefficients of a graph of 24 edges are at most
//! `2^24`.

use crate::error::{Error, invalid, overflow};
use crate::graph::{Graph, MAX_VERTICES, bit};
use crate::poly::{IntPoly, MAX_TUTTE_EDGES, TuttePoly};

/// Undirected edges of one multigraph, loops `(v, v)` and parallel edges included.
#[derive(Clone, Copy)]
struct Multi {
    edges: [(u8, u8); MAX_TUTTE_EDGES],
    len: usize,
}

impl Multi {
    fn from_graph(g: &Graph) -> Self {
        let mut out = Self {
            edges: [(0, 0); MAX_TUTTE_EDGES],
            len: 0,
        };
        for [u, v] in g.edges() {
            if out.len >= MAX_TUTTE_EDGES {
                break;
            }
            let (Ok(a), Ok(b)) = (u8::try_from(u), u8::try_from(v)) else {
                break;
            };
            out.set(out.len, (a, b));
            out.len += 1;
        }
        out
    }

    fn edge(self, i: usize) -> (u8, u8) {
        match self.edges.get(i) {
            Some(e) => *e,
            None => (0, 0),
        }
    }

    fn set(&mut self, i: usize, e: (u8, u8)) {
        if let Some(slot) = self.edges.get_mut(i) {
            *slot = e;
        }
    }

    /// Drops the edge at `idx` by moving the last edge into its place.
    #[must_use]
    fn without(self, idx: usize) -> Self {
        let mut out = self;
        let last = out.len.saturating_sub(1);
        if idx < last {
            out.set(idx, out.edge(last));
        }
        out.len = last;
        out
    }

    /// Drops the edge `(keep, gone)` and renames every `gone` to `keep`.
    #[must_use]
    fn contract_at(self, idx: usize) -> Self {
        let (keep, gone) = self.edge(idx);
        let mut out = self.without(idx);
        let mut i = 0;
        while i < out.len {
            let (a, b) = out.edge(i);
            let a = if a == gone { keep } else { a };
            let b = if b == gone { keep } else { b };
            out.set(i, (a, b));
            i += 1;
        }
        out
    }
}

/// The other end of an undirected edge that touches `x` (none for a loop or a miss).
fn other_end(a: u8, b: u8, x: u8) -> Option<u8> {
    if a == b {
        None
    } else if a == x {
        Some(b)
    } else if b == x {
        Some(a)
    } else {
        None
    }
}

fn push(stack: &mut [u8; MAX_VERTICES], sp: &mut usize, v: u8) {
    if let Some(slot) = stack.get_mut(*sp) {
        *slot = v;
        *sp += 1;
    }
}

fn pop(stack: &[u8; MAX_VERTICES], sp: &mut usize) -> Option<u8> {
    if *sp == 0 {
        None
    } else {
        *sp -= 1;
        stack.get(*sp).copied()
    }
}

/// True when removing this one copy of the edge separates its ends.
fn is_bridge(g: &Multi, idx: usize) -> bool {
    let (u, v) = g.edge(idx);
    if u == v {
        return false;
    }
    let mut seen = bit(usize::from(u));
    let mut stack = [0_u8; MAX_VERTICES];
    let mut sp = 0_usize;
    push(&mut stack, &mut sp, u);
    while sp > 0 {
        let Some(x) = pop(&stack, &mut sp) else {
            break;
        };
        let mut i = 0;
        while i < g.len {
            if i != idx {
                let (a, b) = g.edge(i);
                if let Some(y) = other_end(a, b, x) {
                    let mark = bit(usize::from(y));
                    if seen & mark == 0 {
                        seen |= mark;
                        push(&mut stack, &mut sp, y);
                    }
                }
            }
            i += 1;
        }
    }
    seen & bit(usize::from(v)) == 0
}

fn find_bridge(g: &Multi) -> Option<usize> {
    (0..g.len).find(|&i| is_bridge(g, i))
}

/// Deletes every loop. Each deleted loop is one factor `y`.
fn strip_loops(g: &mut Multi) -> usize {
    let mut loops = 0_usize;
    let mut i = 0_usize;
    while i < g.len {
        let (u, v) = g.edge(i);
        if u == v {
            *g = g.without(i);
            loops += 1;
        } else {
            i += 1;
        }
    }
    loops
}

/// Contracts every bridge and deletes every loop. Returns those two counts.
fn reduce(g: &mut Multi) -> (usize, usize) {
    let mut bridges = 0_usize;
    let mut loops = 0_usize;
    loop {
        loops += strip_loops(g);
        if let Some(i) = find_bridge(g) {
            *g = g.contract_at(i);
            bridges += 1;
        } else {
            break;
        }
    }
    (bridges, loops)
}

/// The monomial `x^i y^j`.
fn monomial(i: usize, j: usize) -> Result<TuttePoly, Error> {
    let mut t = TuttePoly::zero();
    t.add(i, j, 1)?;
    Ok(t)
}

/// Adds every coefficient of `src` into `out`.
fn copy_into(out: &mut TuttePoly, src: &TuttePoly) -> Result<(), Error> {
    for i in 0..=src.x_degree() {
        for j in 0..=src.y_degree() {
            let c = src.coefficient(i, j);
            if c != 0 {
                out.add(i, j, c)?;
            }
        }
    }
    Ok(())
}

fn add_polys(a: &TuttePoly, b: &TuttePoly) -> Result<TuttePoly, Error> {
    let mut out = TuttePoly::zero();
    copy_into(&mut out, a)?;
    copy_into(&mut out, b)?;
    Ok(out)
}

/// Multiplies by `x^dx y^dy` (a shift of the exponents).
fn shift(src: &TuttePoly, dx: usize, dy: usize) -> Result<TuttePoly, Error> {
    let mut out = TuttePoly::zero();
    for i in 0..=src.x_degree() {
        for j in 0..=src.y_degree() {
            let c = src.coefficient(i, j);
            if c != 0 {
                out.add(i + dx, j + dy, c)?;
            }
        }
    }
    Ok(out)
}

fn deletion_contraction(mut g: Multi) -> Result<TuttePoly, Error> {
    let (bridges, loops) = reduce(&mut g);
    if g.len == 0 {
        return monomial(bridges, loops);
    }
    let deleted = deletion_contraction(g.without(0))?;
    let contracted = deletion_contraction(g.contract_at(0))?;
    shift(&add_polys(&deleted, &contracted)?, bridges, loops)
}

/// Gives the Tutte polynomial of a graph. You can read counts from it, such as the number
/// of spanning trees. Use it when you want many facts from one result.
///
/// The Tutte polynomial `T(x, y)` of `g`.
///
/// A graph with no edge has `T = 1`. For an edge `e`, `T` is `y T(g - e)` when `e` is a
/// loop, `x T(g / e)` when `e` is a bridge (removing that one copy separates its ends), and
/// `T(g - e) + T(g / e)` otherwise. Contraction renames one end of `e` to the other, so
/// parallel copies of `e` become loops.
///
/// # Usage
///
/// For `T(x, y)` itself or several invariants from it; for the tree count alone use
/// [`spanning_tree_count`](crate::spanning_tree_count). `g` has at most
/// [`MAX_TUTTE_EDGES`] (24) edges: check [`Graph::size`] (edges), not [`Graph::order`]
/// (vertices). The time is exponential in the edge count. A graph with no edge gives 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] `g` when `g` has more than [`MAX_TUTTE_EDGES`] edges.
/// [`Error::NoValue`] when an exponent is above [`MAX_TUTTE_EDGES`] or a coefficient does
/// not fit `u64`. An overflow is that error, never a wrapped value.
///
/// # Citation
///
/// Citation status from `spec/tutte.yaml` (copied; `read: none` means no source text was read):
/// - Tutte, W. T., A contribution to the theory of chromatic polynomials (1954; not read in the seed session); locator: `missing`; read: `none`.
/// - Bondy, J. A. and Murty, U. S. R., Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/tutte.md#tutte_polynomial`
/// - Tutte (1954), A Contribution to the Theory of Chromatic Polynomials: locator missing; read: none; role: algorithm
/// - Bondy and Murty, Graph Theory: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Tutte (1954) and Bondy and Murty; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u64`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, tutte_polynomial};
/// let t = tutte_polynomial(&Graph::cycle(3).unwrap()).unwrap(); // x^2 + x + y
/// assert_eq!((t.coefficient(2, 0), t.coefficient(1, 0), t.coefficient(0, 1)), (1, 1, 1));
/// ```
///
/// # How it fits
///
/// The method is [deletion and
/// contraction](https://en.wikipedia.org/wiki/Deletion%E2%80%93contraction_formula) of
/// edges; see the [Tutte polynomial](https://en.wikipedia.org/wiki/Tutte_polynomial). Call
/// [`spanning_tree_count`](crate::spanning_tree_count) when you need only the tree count,
/// and [`chromatic_polynomial`](crate::chromatic_polynomial) when you need only the
/// colourings.
///
/// # See also
///
/// - [`flow_polynomial`]: the nowhere-zero flows, from `T(0, 1 - x)`.
/// - [`reliability_polynomial`]: all-terminal reliability, from `T`.
/// - [`chromatic_polynomial`](crate::chromatic_polynomial): colorings.
/// - [`spanning_tree_count`](crate::spanning_tree_count): `T(1, 1)` of a connected graph.
pub fn tutte_polynomial(g: &Graph) -> Result<TuttePoly, Error> {
    if g.size() > MAX_TUTTE_EDGES {
        return Err(invalid("g", "must have at most MAX_TUTTE_EDGES edges"));
    }
    deletion_contraction(Multi::from_graph(g))
}

/// Adds `scale * x^offset * (1-x)^power` using checked binomial coefficients.
fn expand(out: &mut IntPoly, offset: usize, power: usize, scale: i128) -> Result<(), Error> {
    let mut term = scale;
    for k in 0..=power {
        let degree = offset + k;
        let value = out
            .coefficient(degree)
            .checked_add(term)
            .ok_or_else(overflow)?;
        out.set(degree, value);
        if k < power {
            let numerator = i128::try_from(power - k).map_err(|_| overflow())?;
            let denominator = i128::try_from(k + 1).map_err(|_| overflow())?;
            term = term.checked_mul(-numerator).ok_or_else(overflow)? / denominator;
        }
    }
    Ok(())
}

/// The nowhere-zero flow polynomial `F(x) = (-1)^(m-n+c) T(0, 1-x)`.
///
/// Uses Tutte deletion-contraction (exponential in the edge count), followed by
/// quadratic binomial expansion. Storage is fixed; no allocation is performed.
///
/// # Usage
///
/// Pass a graph with at most 24 edges. Evaluate the returned polynomial at an
/// integer group order to count nowhere-zero flows.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `g` above 24 edges, and [`Error::NoValue`]
/// if a coefficient or intermediate value does not fit `i128`.
///
/// # Citation
///
/// Citation status from `spec/tutte_more.yaml` (copied; `read: none` means no source text was read):
/// - Tutte, W. T., A contribution to the theory of chromatic polynomials (1954); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/tutte.md#flow_polynomial`
/// - Tutte (1954), A Contribution to the Theory of Chromatic Polynomials: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Tutte (1954); closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, tutte::flow_polynomial};
/// assert_eq!(flow_polynomial(&Graph::cycle(5).unwrap()).unwrap().coefficients(), &[-1, 1]);
/// ```
///
/// # See also
///
/// - [`tutte_polynomial`]: the bivariate polynomial specialized here.
/// - [`crate::chromatic::chromatic_polynomial`]: the proper-coloring polynomial.
pub fn flow_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    let t = tutte_polynomial(g)?;
    let nullity = g.size() + crate::metric::component_count(g) - g.order();
    let sign = if nullity % 2 == 0 { 1 } else { -1 };
    let mut out = IntPoly::zero();
    for j in 0..=t.y_degree() {
        expand(&mut out, 0, j, sign * i128::from(t.coefficient(0, j)))?;
    }
    Ok(out)
}

/// The all-terminal reliability polynomial in the edge survival probability `p`.
///
/// Disconnected graphs give zero; graphs of order at most one give one.
/// For a connected graph, expands `sum_j (sum_i t_ij) p^(n-1) (1-p)^(m-n+1-j)`.
/// Uses exponential Tutte deletion-contraction followed by quadratic expansion,
/// with fixed storage and no allocation.
///
/// # Usage
///
/// Pass a graph with at most 24 edges to obtain coefficients in ascending powers
/// of the survival probability. The polynomial describes connectivity when
/// edges survive independently with the same probability.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `g` above 24 edges, and [`Error::NoValue`]
/// if a coefficient or intermediate value does not fit `i128`.
///
/// # Citation
///
/// Citation status from `spec/tutte_more.yaml` (copied; `read: none` means no source text was read):
/// - Tutte, W. T., A contribution to the theory of chromatic polynomials (1954); locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: published. Method: `docs/methods/tutte.md#reliability_polynomial`
/// - Tutte (1954), A Contribution to the Theory of Chromatic Polynomials: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Tutte (1954); closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `i128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, tutte::reliability_polynomial};
/// assert_eq!(reliability_polynomial(&Graph::path(4).unwrap()).unwrap().coefficients(), &[0, 0, 0, 1]);
/// ```
///
/// # See also
///
/// - [`tutte_polynomial`]: the bivariate polynomial specialized here.
/// - [`crate::trees::spanning_tree_count`]: counts minimal connected spanning subgraphs.
pub fn reliability_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    let t = tutte_polynomial(g)?;
    let mut out = IntPoly::zero();
    if g.order() <= 1 {
        out.set(0, 1);
    } else if crate::metric::component_count(g) == 1 {
        let rank = g.order() - 1;
        let nullity = g.size() - rank;
        for j in 0..=t.y_degree() {
            let sum = (0..=t.x_degree()).try_fold(0_i128, |acc, i| {
                acc.checked_add(i128::from(t.coefficient(i, j)))
                    .ok_or_else(overflow)
            })?;
            expand(&mut out, rank, nullity - j, sum)?;
        }
    }
    Ok(out)
}
