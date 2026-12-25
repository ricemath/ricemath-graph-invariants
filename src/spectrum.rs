//! The spectra of a graph: the eigenvalues of the adjacency matrix, the Laplacian, the
//! signless Laplacian and the normalized Laplacian (seed; complete).
//!
//! Status: implemented (seed). Every function builds its matrix in `T` and runs the cyclic
//! Jacobi method of design point C6 (`PLAN.md`); each eigenvalue is within
//! `k eps max(1, max |lambda|)` of the exact one, `k` the bound of its fixture row (at most 64
//! in the fixtures).

use crate::eigen::{Square, put, symmetric_eigenvalues};
use crate::error::{Error, check_out};
use crate::float::Float;
use crate::graph::{Graph, MAX_VERTICES};

/// The four symmetric matrices of a graph (design point C6 of `PLAN.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// `A`: 1 for an edge, else 0.
    Adjacency,
    /// `L = D - A`.
    Laplacian,
    /// `Q = D + A`.
    SignlessLaplacian,
    /// `I - D^(-1/2) A D^(-1/2)`, with 0 on the diagonal of an isolated vertex; the entry of
    /// an edge `{u, v}` is `-(1 / sqrt(d_u d_v))`, the product `d_u d_v` formed exactly.
    NormalizedLaplacian,
}

/// The matrix of `kind` for `g`, built in `T` (the operations of `tools/oracle/mirror.py`).
fn matrix_of<T: Float>(g: &Graph, kind: Kind) -> Square<T> {
    let mut a = [[T::ZERO; MAX_VERTICES]; MAX_VERTICES];
    let n = g.order();
    for i in 0..n {
        let di = g.degree(i);
        for j in 0..n {
            let edge = g.has_edge(i, j);
            let v = match kind {
                Kind::Laplacian | Kind::SignlessLaplacian if i == j => T::from_usize(di),
                Kind::Adjacency | Kind::SignlessLaplacian if edge => T::ONE,
                Kind::Laplacian if edge => -T::ONE,
                Kind::NormalizedLaplacian if i == j && di > 0 => T::ONE,
                Kind::NormalizedLaplacian if edge => {
                    -(T::ONE / T::from_usize(di * g.degree(j)).sqrt())
                }
                _ => T::ZERO,
            };
            put(&mut a, i, j, v);
        }
    }
    a
}

/// Writes the eigenvalues of the matrix of `kind` to `out[..n]`, ascending; returns `n`.
fn spectrum_of<T: Float>(g: &Graph, kind: Kind, out: &mut [T]) -> Result<usize, Error> {
    check_out(out, g.order())?;
    let mut a = matrix_of::<T>(g, kind);
    symmetric_eigenvalues(&mut a, g.order(), out)
}

/// Gives the eigenvalues of the adjacency matrix of a graph, from low to high, as decimal
/// numbers. Use it to study how the edges of a graph are laid out.
///
/// The eigenvalues of the adjacency matrix of `g`, ascending, in `out[..n]`; returns
/// `n = g.order()`.
///
/// The method is the cyclic Jacobi method of design point C6 (`PLAN.md`). Each eigenvalue is
/// within `k eps max(1, max |lambda|)` of the exact one, `k` the bound of its fixture row (at
/// most 64 in the fixtures of the seed).
///
/// # Usage
///
/// For the eigenvalues of the 0/1 adjacency matrix `A`; for degree-based matrices use the
/// Laplacian forms under See also.
/// `g` has at most 32 vertices; `out` holds at least `g.order()` values and only
/// `out[..n]` is written, so do not read past `n`. The error bound scales with the epsilon
/// of `T`: use `f64` unless `f32` precision is enough, and compare with a tolerance.
///
/// # Errors
///
/// [`Error::InvalidInput`] `out` when `out.len() < g.order()`; [`Error::NoValue`] when the
/// Jacobi method does not converge within 64 sweeps.
///
/// # Citation
///
/// Citation status from `spec/spectrum.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Golub, G. H. and Van Loan, C. F., Matrix Computations (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/spectrum.md#adjacency_spectrum`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written
///
/// # Number type
///
/// Generic float rule: the result and all arithmetic use the caller's float type `T`
/// (spec types `f32`, `f64`); no other float type is used.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, adjacency_spectrum};
/// let mut ev = [0.0_f64; 10];
/// assert_eq!(adjacency_spectrum(&Graph::petersen(), &mut ev), Ok(10));
/// // The Petersen graph: -2 (4 times), 1 (5 times), 3.
/// assert!((ev[0] + 2.0).abs() < 1e-13 && (ev[4] - 1.0).abs() < 1e-13);
/// assert!((ev[9] - 3.0).abs() < 1e-13);
/// ```
///
/// # How it fits
///
/// The method is the [cyclic Jacobi
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm). Call
/// [`laplacian_spectrum`] or [`signless_laplacian_spectrum`] for the degree-based matrices.
/// Call [`characteristic_polynomial`](crate::characteristic_polynomial) when you need the
/// same values as the roots of an exact polynomial.
///
/// # See also
///
/// - [`laplacian_spectrum`]: of `D - A`.
/// - [`signless_laplacian_spectrum`]: of `D + A`.
/// - [`characteristic_polynomial`](crate::characteristic_polynomial): exact, with these roots.
pub fn adjacency_spectrum<T: Float>(g: &Graph, out: &mut [T]) -> Result<usize, Error> {
    spectrum_of(g, Kind::Adjacency, out)
}

/// Gives the eigenvalues of the Laplacian matrix of a graph, from low to high, as decimal
/// numbers. The number of zeros is the number of separate pieces of the graph. Use it for
/// questions about connection and flow.
///
/// The eigenvalues of the Laplacian `L = D - A` of `g`, ascending, in `out[..n]`; returns
/// `n = g.order()`.
///
/// # Usage
///
/// For the eigenvalues of `L = D - A` (the number of zeros is the component count; in
/// floating point, test for zero with a tolerance, not `==`).
/// `g` has at most 32 vertices; `out` holds at least `g.order()` values and only
/// `out[..n]` is written, so do not read past `n`. The error bound scales with the epsilon
/// of `T`: use `f64` unless `f32` precision is enough, and compare with a tolerance.
///
/// # Errors
///
/// [`Error::InvalidInput`] `out` when `out.len() < g.order()`; [`Error::NoValue`] when the
/// Jacobi method does not converge within 64 sweeps.
///
/// # Citation
///
/// Citation status from `spec/spectrum.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Golub, G. H. and Van Loan, C. F., Matrix Computations (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/spectrum.md#laplacian_spectrum`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written
///
/// # Number type
///
/// Generic float rule: the result and all arithmetic use the caller's float type `T`
/// (spec types `f32`, `f64`); no other float type is used.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, laplacian_spectrum};
/// let mut ev = [0.0_f64; 4];
/// assert_eq!(laplacian_spectrum(&Graph::complete(4).unwrap(), &mut ev), Ok(4)); // 0, 4, 4, 4
/// assert!(ev[0].abs() < 1e-14 && (ev[3] - 4.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// The method is the [cyclic Jacobi
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm). Call
/// [`component_count`](crate::component_count) for the exact number of pieces, and
/// [`spanning_tree_count`](crate::spanning_tree_count) for the exact number of spanning
/// trees. Call [`normalized_laplacian_spectrum`] for values that the degrees scale.
///
/// # See also
///
/// - [`signless_laplacian_spectrum`]: of `D + A`.
/// - [`normalized_laplacian_spectrum`]: scaled by the degrees, in `[0, 2]`.
/// - [`component_count`](crate::component_count): the exact number of zeros.
/// - [`spanning_tree_count`](crate::spanning_tree_count): exact, from `L`.
pub fn laplacian_spectrum<T: Float>(g: &Graph, out: &mut [T]) -> Result<usize, Error> {
    spectrum_of(g, Kind::Laplacian, out)
}

/// Gives the eigenvalues of the signless Laplacian matrix (degrees plus adjacency), from
/// low to high, as decimal numbers. Use it to study the bipartite pieces of a graph.
///
/// The eigenvalues of the signless Laplacian `Q = D + A` of `g`, ascending, in `out[..n]`;
/// returns `n = g.order()`.
///
/// # Usage
///
/// For the eigenvalues of `Q = D + A`; do not use it where `D - A` is meant (the two
/// spectra agree for a bipartite graph, not in general).
/// `g` has at most 32 vertices; `out` holds at least `g.order()` values and only
/// `out[..n]` is written, so do not read past `n`. The error bound scales with the epsilon
/// of `T`: use `f64` unless `f32` precision is enough, and compare with a tolerance.
///
/// # Errors
///
/// [`Error::InvalidInput`] `out` when `out.len() < g.order()`; [`Error::NoValue`] when the
/// Jacobi method does not converge within 64 sweeps.
///
/// # Citation
///
/// Citation status from `spec/spectrum.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Golub, G. H. and Van Loan, C. F., Matrix Computations (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/spectrum.md#signless_laplacian_spectrum`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written
///
/// # Number type
///
/// Generic float rule: the result and all arithmetic use the caller's float type `T`
/// (spec types `f32`, `f64`); no other float type is used.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, signless_laplacian_spectrum};
/// let mut ev = [0.0_f64; 3];
/// assert_eq!(signless_laplacian_spectrum(&Graph::complete(3).unwrap(), &mut ev), Ok(3));
/// assert!((ev[0] - 1.0).abs() < 1e-14 && (ev[2] - 4.0).abs() < 1e-14); // 1, 1, 4
/// ```
///
/// # How it fits
///
/// The method is the [cyclic Jacobi
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm). Compare it with
/// [`laplacian_spectrum`], which uses the degrees minus the adjacency. For a [bipartite
/// graph](https://en.wikipedia.org/wiki/Bipartite_graph) the two spectra are equal.
///
/// # See also
///
/// - [`laplacian_spectrum`]: of `D - A`; the same values for a bipartite graph.
/// - [`adjacency_spectrum`]: of `A` alone.
pub fn signless_laplacian_spectrum<T: Float>(g: &Graph, out: &mut [T]) -> Result<usize, Error> {
    spectrum_of(g, Kind::SignlessLaplacian, out)
}

/// Gives the eigenvalues of the normalized Laplacian matrix of a graph, from low to high,
/// as decimal numbers. All values are between 0 and 2, so you can compare graphs of
/// different sizes.
///
/// The eigenvalues of the normalized Laplacian `I - D^(-1/2) A D^(-1/2)` of `g` (0 on the
/// diagonal of an isolated vertex), ascending, in `out[..n]`; returns `n = g.order()`. They
/// lie in `[0, 2]`.
///
/// # Usage
///
/// To compare graphs of different degrees: the values lie in `[0, 2]`, up to rounding. An
/// isolated vertex gives a value 0. For unscaled values use [`laplacian_spectrum`].
/// `g` has at most 32 vertices; `out` holds at least `g.order()` values and only
/// `out[..n]` is written, so do not read past `n`. The error bound scales with the epsilon
/// of `T`: use `f64` unless `f32` precision is enough, and compare with a tolerance.
///
/// # Errors
///
/// [`Error::InvalidInput`] `out` when `out.len() < g.order()`; [`Error::NoValue`] when the
/// Jacobi method does not converge within 64 sweeps.
///
/// # Citation
///
/// Citation status from `spec/spectrum.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Golub, G. H. and Van Loan, C. F., Matrix Computations (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/spectrum.md#normalized_laplacian_spectrum`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: algorithm
/// - Golub and Van Loan, Matrix Computations: locator missing; read: none; role: algorithm
/// - Gap: no source was read (read: none); the method is named in Biggs and Golub and Van Loan; closed when a source is read and its locator is written
///
/// # Number type
///
/// Generic float rule: the result and all arithmetic use the caller's float type `T`
/// (spec types `f32`, `f64`); no other float type is used.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, normalized_laplacian_spectrum};
/// let mut ev = [0.0_f64; 2];
/// assert_eq!(normalized_laplacian_spectrum(&Graph::path(2).unwrap(), &mut ev), Ok(2));
/// assert!(ev[0].abs() < 1e-15 && (ev[1] - 2.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// The method is the [cyclic Jacobi
/// method](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm). Call
/// [`laplacian_spectrum`] for the values without the scaling by the degrees, and
/// [`adjacency_spectrum`] for the adjacency matrix.
///
/// # See also
///
/// - [`laplacian_spectrum`]: of `D - A`, not scaled.
/// - [`adjacency_spectrum`]: of `A`.
pub fn normalized_laplacian_spectrum<T: Float>(g: &Graph, out: &mut [T]) -> Result<usize, Error> {
    spectrum_of(g, Kind::NormalizedLaplacian, out)
}

#[cfg(test)]
mod tests {
    use super::{Kind, matrix_of};
    use crate::eigen::at;
    use crate::graph::Graph;

    #[test]
    fn matrices() {
        let g = Graph::from_edges(3, &[[0, 1], [1, 2]]).unwrap();
        let a = matrix_of::<f64>(&g, Kind::Adjacency);
        let l = matrix_of::<f64>(&g, Kind::Laplacian);
        let q = matrix_of::<f32>(&g, Kind::SignlessLaplacian);
        let nl = matrix_of::<f64>(&g, Kind::NormalizedLaplacian);
        assert!(at(&a, 0, 1) > 0.5 && at(&a, 0, 2).abs() < 0.5);
        assert!((at(&l, 1, 1) - 2.0).abs() < 1e-15 && (at(&l, 0, 1) + 1.0).abs() < 1e-15);
        assert!((at(&q, 1, 1) - 2.0).abs() < 1e-7 && (at(&q, 1, 2) - 1.0).abs() < 1e-7);
        assert!((at(&nl, 0, 1) + core::f64::consts::FRAC_1_SQRT_2).abs() < 1e-15);
        let iso = matrix_of::<f64>(&Graph::empty(2).unwrap(), Kind::NormalizedLaplacian);
        assert!(at(&iso, 0, 0).abs() < 0.5);
    }
}
