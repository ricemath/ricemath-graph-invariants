//! Exact characteristic polynomials of adjacency, Laplacian, signless and distance matrices.
//!
//! Status: implemented. `det(x I - M)` is an [`IntPoly`] (coefficients from `x^0` up, monic of
//! degree `n`); the graph with no vertex gives the constant 1. `M` is the adjacency matrix
//! `A`, the Laplacian `L = D - A`, the signless Laplacian `Q = D + A`, or the distance matrix.
//! Distances use breadth-first search; a disconnected graph gives `Error::NoValue`.
//!
//! Method (the error rows of the fixtures follow it):
//!
//! ```text
//! Faddeev-LeVerrier in i128, every +, - and * checked (an overflow is Error::NoValue):
//! c_n = 1; M_0 = 0 (n x n)
//! for k = 1..=n:
//!     M_k = M * M_(k-1) + c_(n-k+1) I          (products summed over t ascending)
//!     c_(n-k) = -trace(M * M_k) / k            (an exact division)
//! ```
//!
//! The matrices are stack arrays `[[i128; MAX_VERTICES]; MAX_VERTICES]` (no allocation). Three
//! Laplacian rows of 32 vertices (`K_32`, `K_16,16` and a dense random graph) are `NoValue`.

use crate::error::{Error, invalid, no_value, overflow};
use crate::graph::{Graph, MAX_VERTICES, bit, lowest};
use crate::poly::IntPoly;

/// A square integer matrix. A function uses the leading `n x n` block.
type Mat = [[i128; MAX_VERTICES]; MAX_VERTICES];

/// Which matrix a characteristic polynomial uses.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// The adjacency matrix.
    Adjacency,
    /// The Laplacian `D - A`.
    Laplacian,
    /// The signless Laplacian `D + A`.
    Signless,
    /// The shortest-path distance matrix.
    Distance,
    /// The Seidel matrix `J - I - 2A`.
    Seidel,
}

/// The entry `(i, j)` (0 when out of range).
fn at(m: &Mat, i: usize, j: usize) -> i128 {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0)
}

/// Sets the entry `(i, j)` (ignored when out of range).
fn put(m: &mut Mat, i: usize, j: usize, value: i128) {
    if let Some(slot) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *slot = value;
    }
}

/// The coefficient of `x^index` (0 when out of range).
fn coeff_at(coeffs: &[i128], index: usize) -> i128 {
    coeffs.get(index).copied().unwrap_or(0)
}

/// One entry of a non-distance matrix (distances are filled separately).
fn entry(kind: Kind, degree: i128, diagonal: bool, edge: bool) -> i128 {
    match kind {
        Kind::Adjacency | Kind::Signless if !diagonal => i128::from(edge),
        Kind::Laplacian | Kind::Signless if diagonal => degree,
        Kind::Laplacian => -i128::from(edge),
        Kind::Seidel if !diagonal => 1 - 2 * i128::from(edge),
        Kind::Adjacency | Kind::Signless | Kind::Distance | Kind::Seidel => 0,
    }
}

/// The requested matrix of `g`, in the leading `n x n` block.
fn matrix(g: &Graph, kind: Kind) -> Result<Mat, Error> {
    if let Kind::Distance = kind {
        return distance_matrix(g);
    }
    let n = g.order();
    let mut m = [[0_i128; MAX_VERTICES]; MAX_VERTICES];
    for i in 0..n {
        let degree = i128::try_from(g.degree(i)).unwrap_or(0);
        for j in 0..n {
            put(&mut m, i, j, entry(kind, degree, i == j, g.has_edge(i, j)));
        }
    }
    Ok(m)
}

/// Fill each distance row by breadth-first frontiers, rejecting unreachable vertices.
fn distance_matrix(g: &Graph) -> Result<Mat, Error> {
    let mut m = [[0_i128; MAX_VERTICES]; MAX_VERTICES];
    for source in 0..g.order() {
        let mut frontier = bit(source);
        let mut seen = frontier;
        let mut depth = 0_i128;
        while frontier != 0 {
            let mut next = 0;
            while frontier != 0 {
                let v = lowest(frontier);
                frontier &= frontier - 1;
                put(&mut m, source, v, depth);
                next |= g.neighbors(v);
            }
            frontier = next & !seen;
            seen |= frontier;
            // There are at most 32 layers, so this distance cannot overflow.
            depth += 1;
        }
        if seen != g.vertex_set() {
            return Err(no_value("the graph is not connected"));
        }
    }
    Ok(m)
}

/// The sum of `left[i][t] * right[t][j]` for `t` from 0 up (that order; a partial sum that
/// does not fit `i128` is [`Error::NoValue`]).
fn dot(left: &Mat, right: &Mat, i: usize, j: usize, n: usize) -> Result<i128, Error> {
    let mut sum = 0_i128;
    for t in 0..n {
        let term = at(left, i, t)
            .checked_mul(at(right, t, j))
            .ok_or_else(overflow)?;
        sum = sum.checked_add(term).ok_or_else(overflow)?;
    }
    Ok(sum)
}

/// `out = left * right` on the leading `n x n` block.
fn fill_product(left: &Mat, right: &Mat, n: usize, out: &mut Mat) -> Result<(), Error> {
    for i in 0..n {
        for j in 0..n {
            put(out, i, j, dot(left, right, i, j, n)?);
        }
    }
    Ok(())
}

/// `out = prod + scale * I` on the leading `n x n` block.
fn add_identity(prod: &Mat, scale: i128, n: usize, out: &mut Mat) -> Result<(), Error> {
    for i in 0..n {
        for j in 0..n {
            let mut value = at(prod, i, j);
            if i == j {
                value = value.checked_add(scale).ok_or_else(overflow)?;
            }
            put(out, i, j, value);
        }
    }
    Ok(())
}

/// `trace(left * right)`, rows summed ascending after each inner product.
fn trace_product(left: &Mat, right: &Mat, n: usize) -> Result<i128, Error> {
    let mut trace = 0_i128;
    for i in 0..n {
        trace = trace
            .checked_add(dot(left, right, i, i, n)?)
            .ok_or_else(overflow)?;
    }
    Ok(trace)
}

/// `-trace / k` when the division is exact.
fn scaled_trace(trace: i128, k: usize) -> Result<i128, Error> {
    let divisor = i128::try_from(k).map_err(|_| overflow())?;
    if trace.checked_rem(divisor).ok_or_else(overflow)? != 0 {
        return Err(overflow());
    }
    trace
        .checked_div(divisor)
        .and_then(i128::checked_neg)
        .ok_or_else(overflow)
}

/// The polynomial with coefficients `c[0..=n]` (`c[n]` is the leading 1).
fn into_poly(coeffs: &[i128], n: usize) -> IntPoly {
    let mut poly = IntPoly::zero();
    for (power, &value) in coeffs.iter().enumerate().take(n.saturating_add(1)) {
        poly.set(power, value);
    }
    poly
}

/// `det(x I - m)` by the Faddeev-LeVerrier recursion of the module doc.
fn leverrier(m: &Mat, n: usize) -> Result<IntPoly, Error> {
    let mut coeffs = [0_i128; MAX_VERTICES + 1];
    if let Some(lead) = coeffs.get_mut(n) {
        *lead = 1;
    }
    let mut mk = [[0_i128; MAX_VERTICES]; MAX_VERTICES];
    let mut prod = [[0_i128; MAX_VERTICES]; MAX_VERTICES];
    for k in 1..=n {
        let scale = coeff_at(&coeffs, n + 1 - k);
        fill_product(m, &mk, n, &mut prod)?;
        add_identity(&prod, scale, n, &mut mk)?;
        let trace = trace_product(m, &mk, n)?;
        if let Some(slot) = coeffs.get_mut(n - k) {
            *slot = scaled_trace(trace, k)?;
        }
    }
    Ok(into_poly(&coeffs, n))
}

/// Gives the exact polynomial whose roots are the adjacency eigenvalues of a graph. Use it
/// when you need whole-number coefficients, not rounded decimals.
///
/// The characteristic polynomial `det(x I - A)` of the adjacency matrix of `g`.
///
/// # Usage
///
/// Use this for exact adjacency coefficients; use
/// [`laplacian_characteristic_polynomial`] for `L = D - A` instead.
/// `g` is any simple undirected [`Graph`] with 0 to [`MAX_VERTICES`] (32) vertices.
/// Coefficients run from `x^0` up; the polynomial is monic of degree `g.order()`.
/// The graph with no vertex gives the constant `1`, not the zero polynomial.
/// Intermediate arithmetic can overflow even when the final coefficients fit `i128`.
///
/// # Errors
///
/// [`Error::NoValue`] when an intermediate sum, product, negation or exact division
/// of the Faddeev-LeVerrier recursion does not fit `i128`.
///
/// # Citation
///
/// Citation status from `spec/charpoly.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Godsil, C. D., Algebraic Combinatorics (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/charpoly.md#characteristic_polynomial`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Godsil, Algebraic Combinatorics: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs and Godsil; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, characteristic_polynomial};
///
/// let g = Graph::path(2).unwrap();
/// let p = characteristic_polynomial(&g).unwrap();
/// assert_eq!(p.coefficients(), &[-1, 0, 1]); // x^2 - 1
/// ```
///
/// # How it fits
///
/// The method is the [Faddeev-LeVerrier
/// recursion](https://en.wikipedia.org/wiki/Faddeev%E2%80%93LeVerrier_algorithm). Call
/// [`adjacency_spectrum`](crate::adjacency_spectrum) for the roots as decimal numbers, and
/// [`laplacian_characteristic_polynomial`] for the Laplacian.
/// [`matching_polynomial`](crate::matching_polynomial) gives the same polynomial for a
/// graph with no cycle.
///
/// # See also
///
/// - [`laplacian_characteristic_polynomial`]: exact polynomial of `D - A`.
/// - [`adjacency_spectrum`](crate::adjacency_spectrum): floating-point adjacency eigenvalues.
/// - [`matching_polynomial`](crate::matching_polynomial): the same polynomial for forests.
pub fn characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    leverrier(&matrix(g, Kind::Adjacency)?, g.order())
}

/// Gives the exact polynomial whose roots are the Laplacian eigenvalues of a graph. Use it
/// for exact work on the Laplacian spectrum.
///
/// The characteristic polynomial `det(x I - L)` of the Laplacian `L = D - A` of `g`.
///
/// # Usage
///
/// Use this for exact Laplacian coefficients; use [`characteristic_polynomial`]
/// for the adjacency matrix instead. `g` is any simple undirected [`Graph`]
/// with 0 to [`MAX_VERTICES`] (32) vertices. Coefficients run from `x^0` up;
/// the polynomial is monic of degree `g.order()`. The graph with no vertex gives `1`.
/// Do not assume all 32-vertex inputs succeed: intermediate arithmetic can overflow
/// even when the final coefficients fit `i128`.
///
/// # Errors
///
/// [`Error::NoValue`] when an intermediate sum, product, negation or exact division
/// of the Faddeev-LeVerrier recursion does not fit `i128`. In particular, the complete
/// graph on 32 vertices exceeds this intermediate arithmetic range.
///
/// # Citation
///
/// Citation status from `spec/charpoly.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Godsil, C. D., Algebraic Combinatorics (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/charpoly.md#laplacian_characteristic_polynomial`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Godsil, Algebraic Combinatorics: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs and Godsil; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, laplacian_characteristic_polynomial};
///
/// let g = Graph::path(2).unwrap();
/// let p = laplacian_characteristic_polynomial(&g).unwrap();
/// assert_eq!(p.coefficients(), &[0, -2, 1]); // x (x - 2)
/// ```
///
/// # How it fits
///
/// The method is the [Faddeev-LeVerrier
/// recursion](https://en.wikipedia.org/wiki/Faddeev%E2%80%93LeVerrier_algorithm). Call
/// [`laplacian_spectrum`](crate::laplacian_spectrum) for the roots as decimal numbers, and
/// [`characteristic_polynomial`] for the adjacency matrix.
///
/// # See also
///
/// - [`characteristic_polynomial`]: exact polynomial of the adjacency matrix.
/// - [`laplacian_spectrum`](crate::laplacian_spectrum): floating-point Laplacian eigenvalues.
/// - [`spanning_tree_count`](crate::spanning_tree_count): counts spanning trees directly.
pub fn laplacian_characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    leverrier(&matrix(g, Kind::Laplacian)?, g.order())
}

/// The characteristic polynomial `det(x I - Q)` of the signless Laplacian `Q = D + A`.
///
/// Coefficients run from `x^0` up, monic of degree `g.order()`; no vertices gives `1`.
/// Every [`Graph`] is valid. Uses checked `i128` Faddeev-LeVerrier in `O(n^4)` time, no allocation.
///
/// # Usage
///
/// Pass a graph to obtain the exact polynomial of `D + A`. Read coefficients
/// in ascending degree with [`IntPoly::coefficients`].
///
/// # Errors
///
/// Returns [`Error::NoValue`] when an intermediate sum, product or exact division overflows.
///
/// # Citation
///
/// Citation status from `spec/charpoly_more.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/charpoly.md#signless_laplacian_characteristic_polynomial`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
///
/// ```
/// let g = ricemath_graph_invariants::Graph::path(2).unwrap();
/// let p = ricemath_graph_invariants::charpoly::signless_laplacian_characteristic_polynomial(&g)
///     .unwrap();
/// assert_eq!(p.coefficients(), &[0, -2, 1]); // x (x - 2)
/// ```
///
/// # See also
///
/// - [`laplacian_characteristic_polynomial`]: the polynomial of `D - A`.
/// - [`crate::signless_laplacian_spectrum`]: floating-point eigenvalues of `D + A`.
pub fn signless_laplacian_characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    leverrier(&matrix(g, Kind::Signless)?, g.order())
}

/// The characteristic polynomial `det(x I - M)` of the shortest-path distance matrix.
///
/// Coefficients run from `x^0` up, monic of degree `g.order()`; no vertices gives `1`.
/// Distances count edges, with zero diagonal. Private BFS and checked `i128` Faddeev-LeVerrier
/// use fixed stack arrays without allocation and take `O(n^4)` time.
///
/// # Usage
///
/// Pass a connected graph to obtain the exact distance-matrix polynomial.
/// Read coefficients in ascending degree with [`IntPoly::coefficients`].
///
/// # Errors
///
/// Returns [`Error::NoValue`] for a disconnected graph or an overflowing intermediate sum,
/// product or exact division.
///
/// # Citation
///
/// Citation status from `spec/charpoly_more.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/charpoly.md#distance_characteristic_polynomial`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
///
/// ```
/// let g = ricemath_graph_invariants::Graph::path(2).unwrap();
/// let p = ricemath_graph_invariants::charpoly::distance_characteristic_polynomial(&g).unwrap();
/// assert_eq!(p.coefficients(), &[-1, 0, 1]); // x^2 - 1
/// ```
///
/// # See also
///
/// - [`characteristic_polynomial`]: the polynomial of the adjacency matrix.
/// - [`crate::metric::diameter`]: the largest shortest-path distance.
pub fn distance_characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    leverrier(&matrix(g, Kind::Distance)?, g.order())
}

/// The characteristic polynomial `det(x I - S)` for `S = J - I - 2A`.
/// # Usage
/// Ascending coefficients; no vertices gives 1. Checked `i128` Faddeev-LeVerrier takes `O(n^4)` time.
/// # Errors
/// Returns [`Error::NoValue`] if any recurrence intermediate overflows `i128`.
/// # Citation
///
/// Citation status from `spec/charpoly_seidel.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/charpoly.md#seidel_characteristic_polynomial`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs; closed when a source is read and its locator is written
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`, `u128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, charpoly::seidel_characteristic_polynomial};
/// let p = seidel_characteristic_polynomial(&Graph::path(2).unwrap()).unwrap();
/// assert_eq!(p.coefficients(), &[-1, 0, 1]);
/// ```
/// # See also
/// [`characteristic_polynomial`] for the adjacency matrix.
pub fn seidel_characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error> {
    leverrier(&matrix(g, Kind::Seidel)?, g.order())
}
/// A fixed vector of walk counts.
type WalkVector = [u128; MAX_VERTICES];
/// Apply the adjacency matrix `k` times to a vector, checking every addition.
fn walk_vector(g: &Graph, k: u32, mut v: WalkVector) -> Result<WalkVector, Error> {
    for _ in 0..k {
        let mut next = [0_u128; MAX_VERTICES];
        for (i, slot) in next.iter_mut().enumerate().take(g.order()) {
            let mut neighbors = g.neighbors(i);
            while neighbors != 0 {
                *slot = slot
                    .checked_add(v.get(lowest(neighbors)).copied().unwrap_or(0))
                    .ok_or_else(overflow)?;
                neighbors &= neighbors - 1;
            }
        }
        v = next;
    }
    Ok(v)
}
/// The sum of all entries of `A^k`, counting walks with ordered endpoints.
/// # Usage
/// Pass `k <= 128`; length zero gives the vertex count. Iterates from the all-ones
/// vector in `O(k(n + m))` time using fixed stack arrays and checked `u128` sums.
/// # Errors
/// Returns [`Error::InvalidInput`] named `k` above 128, or [`Error::NoValue`] on overflow.
/// # Citation
///
/// Citation status from `spec/charpoly_seidel.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/charpoly.md#walk_count`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`, `u128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, charpoly::walk_count};
/// assert_eq!(walk_count(&Graph::path(3).unwrap(), 1).unwrap(), 4);
/// ```
/// # See also
/// [`closed_walk_count`] for walks returning to their origin.
pub fn walk_count(g: &Graph, k: u32) -> Result<u128, Error> {
    check_walk_length(k)?;
    walk_vector(g, k, [1; MAX_VERTICES])?
        .iter()
        .take(g.order())
        .try_fold(0_u128, |sum, v| sum.checked_add(*v).ok_or_else(overflow))
}
/// The trace of `A^k`, counting walks returning to their starting vertex.
/// # Usage
/// Pass `k <= 128`; length zero gives the vertex count. Iterates from each unit
/// vector in `O(n k(n + m))` time with checked `u128` sums and fixed stack storage.
/// # Errors
/// Returns [`Error::InvalidInput`] named `k` above 128, or [`Error::NoValue`] on overflow.
/// # Citation
///
/// Citation status from `spec/charpoly_seidel.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory; locator: `missing`; read: `none`.
///
/// # References
///
/// - Kind: definition. Method: `docs/methods/charpoly.md#closed_walk_count`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: see-also
///
/// # Number type
///
/// Exact-integer exemption: the result is exact; the computation uses checked integer
/// arithmetic (spec types `i128`, `u128`), no floating point and no caller float type `T`.
/// An overflow is `Error::NoValue`, never a wrong value.
///
/// # Examples
/// ```
/// use ricemath_graph_invariants::{Graph, charpoly::closed_walk_count};
/// assert_eq!(closed_walk_count(&Graph::path(3).unwrap(), 2).unwrap(), 4);
/// ```
/// # See also
/// [`walk_count`] for walks with any endpoints.
pub fn closed_walk_count(g: &Graph, k: u32) -> Result<u128, Error> {
    check_walk_length(k)?;
    (0..g.order()).try_fold(0_u128, |total, source| {
        let v = core::array::from_fn(|i| u128::from(i == source));
        let v = walk_vector(g, k, v)?;
        total
            .checked_add(v.get(source).copied().unwrap_or(0))
            .ok_or_else(overflow)
    })
}
/// Validate the length even for the graph with no vertices.
fn check_walk_length(k: u32) -> Result<(), Error> {
    if k > 128 {
        return Err(invalid("k", "walk length must be at most 128"));
    }
    Ok(())
}
