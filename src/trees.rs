//! The number of spanning trees of a graph (seed; complete).
//!
//! Status: implemented (seed). Method (design point C7 of `PLAN.md`): Kirchhoff's matrix-tree
//! theorem. The count is the determinant of the Laplacian with row and column 0 removed. The
//! determinant is found exactly modulo three primes near `2^62` (Gaussian elimination in
//! `u128` products, inverses by Fermat's little theorem) and joined by the Chinese remainder
//! theorem (Garner's steps). The product of the primes is above `2^185`, and a graph of at
//! most 32 vertices has at most `32^30 = 2^150` spanning trees, so the joined value is the
//! count itself. A count above `u128::MAX` is [`Error::NoValue`].

use crate::error::{Error, overflow};
use crate::graph::{Graph, MAX_VERTICES};

/// The three primes: the largest primes below `2^62`.
const PRIMES: [u64; 3] = [
    4_611_686_018_427_387_847,
    4_611_686_018_427_387_817,
    4_611_686_018_427_387_787,
];

/// `a b mod p`.
fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    let r = u128::from(a) * u128::from(b) % u128::from(p);
    u64::try_from(r).unwrap_or(0)
}

/// `a^e mod p`.
fn pow_mod(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1 % p;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, a, p);
        }
        a = mul_mod(a, a, p);
        e >>= 1;
    }
    r
}

/// `1 / a mod p` for `a` not divisible by the prime `p`.
fn inv_mod(a: u64, p: u64) -> u64 {
    pow_mod(a, p - 2, p)
}

/// The determinant of the reduced Laplacian of `g` modulo the prime `p`.
fn det_mod(g: &Graph, p: u64) -> u64 {
    let k = g.order().saturating_sub(1);
    let mut m = [[0_u64; MAX_VERTICES]; MAX_VERTICES];
    for (i, row) in m.iter_mut().enumerate().take(k) {
        for (j, x) in row.iter_mut().enumerate().take(k) {
            *x = if i == j {
                u64::try_from(g.degree(i + 1)).unwrap_or(0)
            } else if g.has_edge(i + 1, j + 1) {
                p - 1
            } else {
                0
            };
        }
    }
    let mut det = 1_u64;
    for c in 0..k {
        let Some(r) =
            (c..k).find(|&r| m.get(r).and_then(|row| row.get(c)).is_some_and(|&v| v != 0))
        else {
            return 0;
        };
        if r != c {
            m.swap(r, c);
            det = (p - det) % p;
        }
        let pivot_row = m.get(c).copied().unwrap_or([0; MAX_VERTICES]);
        let pivot = pivot_row.get(c).copied().unwrap_or(1);
        det = mul_mod(det, pivot, p);
        let inv = inv_mod(pivot, p);
        for row in m.iter_mut().take(k).skip(c + 1) {
            let f = mul_mod(row.get(c).copied().unwrap_or(0), inv, p);
            if f == 0 {
                continue;
            }
            for (x, &y) in row.iter_mut().zip(pivot_row.iter()).take(k).skip(c) {
                *x = (*x + p - mul_mod(f, y, p)) % p;
            }
        }
    }
    det
}

/// Tells you how many different spanning trees a graph has. Use it to count the ways a
/// network can keep every point joined with the fewest links.
///
/// The number of spanning trees of `g` (0 for a graph that is not connected and for the graph
/// with no vertex; 1 for one vertex).
///
/// # Usage
///
/// For the exact number of spanning trees; it is faster and has a wider graph range than
/// `T(1, 1)` of [`tutte_polynomial`](crate::tutte_polynomial) (at most 24 edges). `g` has at
/// most 32 vertices. A graph that is not connected, or has no vertex, gives 0 (not an
/// error); one vertex gives 1. Dense graphs of high order can exceed `u128`.
///
/// # Errors
///
/// [`Error::NoValue`] when the count is above `u128::MAX` (for example `K_32`, `32^30`).
///
/// # Citation
///
/// Citation status from `spec/trees.yaml` (copied; `read: none` means no source text was read):
/// - Biggs, N., Algebraic Graph Theory (book; not read in the seed session); locator: `missing`; read: `none`.
/// - Godsil, C. D., Algebraic Combinatorics (book; not read in the seed session); locator: `missing`; read: `none`.
/// - mpmath, numpy, scipy and sympy (BSD-3-Clause), value sources of the generator; locator: `routes O, S and X of tools/oracle/gen_fixtures.py; documentation only`; read: `none`.
///
/// # Number type
///
/// Exact-integer exemption: exact results in the spec types `u128`;
/// no floating point and no caller float type `T`.
///
/// # Examples
///
/// ```
/// use ricemath_graph_invariants::{Graph, spanning_tree_count};
/// assert_eq!(spanning_tree_count(&Graph::complete(5).unwrap()), Ok(125)); // 5^3
/// assert_eq!(spanning_tree_count(&Graph::petersen()), Ok(2000));
/// ```
///
/// # How it fits
///
/// The method is the matrix-tree theorem of
/// [Kirchhoff](https://en.wikipedia.org/wiki/Kirchhoff%27s_theorem).
/// [`tutte_polynomial`](crate::tutte_polynomial) gives the same count at `T(1, 1)`, but
/// only for at most 24 edges. [`labeled_tree_count`](crate::labeled_tree_count) gives the
/// count for a complete graph.
///
/// # See also
///
/// - [`tutte_polynomial`](crate::tutte_polynomial): `T(1, 1)` is this count for a connected graph.
/// - [`labeled_tree_count`](crate::labeled_tree_count): the count for a complete graph.
/// - [`laplacian_spectrum`](crate::laplacian_spectrum): the product of the nonzero values / `n`.
pub fn spanning_tree_count(g: &Graph) -> Result<u128, Error> {
    if g.order() == 0 {
        return Ok(0);
    }
    let [p1, p2, p3] = PRIMES;
    let [a1, a2, a3] = PRIMES.map(|p| det_mod(g, p));
    // Garner: x = a1 + p1 t2 + p1 p2 t3 with 0 <= t2 < p2, 0 <= t3 < p3.
    let t2 = mul_mod((a2 + p2 - a1 % p2) % p2, inv_mod(p1 % p2, p2), p2);
    let x12 = u128::from(a1) + u128::from(p1) * u128::from(t2); // < p1 p2 < 2^124
    let x12_mod_p3 = u64::try_from(x12 % u128::from(p3)).unwrap_or(0);
    let p12_mod_p3 = mul_mod(p1 % p3, p2 % p3, p3);
    let t3 = mul_mod((a3 + p3 - x12_mod_p3) % p3, inv_mod(p12_mod_p3, p3), p3);
    let p12 = u128::from(p1) * u128::from(p2);
    p12.checked_mul(u128::from(t3))
        .and_then(|v| v.checked_add(x12))
        .ok_or_else(overflow)
}

#[cfg(test)]
mod tests {
    use super::{PRIMES, inv_mod, mul_mod, pow_mod, spanning_tree_count};
    use crate::error::Error;
    use crate::graph::Graph;

    #[test]
    fn zero_exponent_and_small_prime_pivoting() {
        assert_eq!(pow_mod(3, 0, 5), 1);
        // Cayley's formula gives 4^(4-2) trees for these prime moduli.
        let g = Graph::complete(4).unwrap();
        for p in [5, 7] {
            assert_eq!(super::det_mod(&g, p), 4_u64.pow(2) % p);
        }
        // Two triangles sharing one vertex have 3 * 3 spanning trees.
        // Modulo seven, the leading 2x2 minor vanishes and forces a swap.
        let butterfly =
            Graph::from_edges(5, &[[0, 1], [1, 2], [2, 0], [2, 3], [3, 4], [4, 2]]).unwrap();
        for p in [5, 7, 11] {
            assert_eq!(super::det_mod(&butterfly, p), (3 * 3) % p);
        }
        for n in 2..=8 {
            let path = Graph::path(n).unwrap();
            for p in [3, 5, 7] {
                assert_eq!(super::det_mod(&path, p), 1);
            }
        }
    }

    #[test]
    fn modular_helpers() {
        let p = PRIMES[0];
        assert_eq!(mul_mod(p - 1, p - 1, p), 1);
        assert_eq!(pow_mod(3, p - 1, p), 1);
        assert_eq!(mul_mod(inv_mod(12_345, p), 12_345, p), 1);
    }

    #[test]
    fn small_cases() {
        assert_eq!(spanning_tree_count(&Graph::empty(0).unwrap()), Ok(0));
        assert_eq!(spanning_tree_count(&Graph::empty(1).unwrap()), Ok(1));
        assert_eq!(spanning_tree_count(&Graph::empty(2).unwrap()), Ok(0));
        assert_eq!(spanning_tree_count(&Graph::cycle(7).unwrap()), Ok(7));
        assert!(matches!(
            spanning_tree_count(&Graph::complete(32).unwrap()),
            Err(Error::NoValue { .. })
        ));
    }
}
