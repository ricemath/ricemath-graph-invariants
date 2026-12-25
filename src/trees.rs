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

/// Montgomery arithmetic for an odd modulus `p` with `R = 2^64`. A value `x` is held as
/// `x R mod p`; a product of two held values is `xy R mod p` after one reduction, so the
/// reduction costs one multiply by `-p^-1 mod 2^64` and no division.
#[derive(Clone, Copy)]
struct Mont {
    p: u64,
    /// `-p^-1 mod 2^64`.
    neg_inv: u64,
    /// `R^2 mod p`.
    r2: u64,
}

impl Mont {
    /// The context of the odd modulus `p`.
    fn new(p: u64) -> Self {
        // Newton steps for p^-1 mod 2^64: the start p is right to 3 bits, and each step doubles them.
        let mut inv = p;
        for _ in 0..5 {
            inv = inv.wrapping_mul(2_u64.wrapping_sub(p.wrapping_mul(inv)));
        }
        let p128 = u128::from(p);
        let r2 = (u128::MAX % p128 + 1) % p128;
        Self {
            p,
            neg_inv: inv.wrapping_neg(),
            r2: u64::try_from(r2).unwrap_or(0),
        }
    }

    /// `t R^-1 mod p` for `t < p R`.
    fn reduce(self, t: u128) -> u64 {
        let low = u64::try_from(t & u128::from(u64::MAX)).unwrap_or(0);
        let m = low.wrapping_mul(self.neg_inv);
        // t + m p is divisible by 2^64, and it is below 2^125, so the sum fits in u128.
        let u = (t + u128::from(m) * u128::from(self.p)) >> 64;
        let u = u64::try_from(u).unwrap_or(0);
        if u >= self.p { u - self.p } else { u }
    }

    /// The held form of `a < p`.
    fn to_mont(self, a: u64) -> u64 {
        self.reduce(u128::from(a) * u128::from(self.r2))
    }

    /// The plain value of a held `a`.
    fn value_of(self, a: u64) -> u64 {
        self.reduce(u128::from(a))
    }

    /// The product of two held values.
    fn mul(self, a: u64, b: u64) -> u64 {
        self.reduce(u128::from(a) * u128::from(b))
    }

    /// The held form of `a^e`, for a held `a`.
    fn pow(self, mut a: u64, mut e: u64) -> u64 {
        let mut r = self.to_mont(1);
        while e > 0 {
            // Branch: the product is formed only when the bit is set.
            if e & 1 == 1 {
                r = self.mul(r, a);
            }
            a = self.mul(a, a);
            e >>= 1;
        }
        r
    }
}

/// `a^e mod p`. An odd modulus uses [`Mont`]; an even modulus uses the plain product.
fn pow_mod(a: u64, e: u64, p: u64) -> u64 {
    if p % 2 == 1 && a < p {
        let f = Mont::new(p);
        return f.value_of(f.pow(f.to_mont(a), e));
    }
    pow_mod_plain(a, e, p)
}

/// `a^e mod p` by the plain product (the definition; used for even moduli).
fn pow_mod_plain(mut a: u64, mut e: u64, p: u64) -> u64 {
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
    // Odd p (every prime of `PRIMES`): the elimination runs on held values (see [`Mont`]).
    // The sums and the sign flips are linear, so they hold in the held form too.
    if p % 2 == 0 {
        return det_mod_plain(g, p);
    }
    let f = Mont::new(p);
    let k = g.order().saturating_sub(1);
    let mut m = [[0_u64; MAX_VERTICES]; MAX_VERTICES];
    for (i, row) in m.iter_mut().enumerate().take(k) {
        for (j, x) in row.iter_mut().enumerate().take(k) {
            *x = if i == j {
                f.to_mont(u64::try_from(g.degree(i + 1)).unwrap_or(0))
            } else if g.has_edge(i + 1, j + 1) {
                f.to_mont(p - 1)
            } else {
                0
            };
        }
    }
    let mut det = f.to_mont(1);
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
        det = f.mul(det, pivot);
        let inv = f.pow(pivot, p - 2);
        for row in m.iter_mut().take(k).skip(c + 1) {
            let factor = f.mul(row.get(c).copied().unwrap_or(0), inv);
            if factor == 0 {
                continue;
            }
            for (x, &y) in row.iter_mut().zip(pivot_row.iter()).take(k).skip(c) {
                *x = (*x + p - f.mul(factor, y)) % p;
            }
        }
    }
    f.value_of(det)
}

/// The determinant of the reduced Laplacian of `g` modulo the prime `p` by the plain product
/// (the definition; used for even moduli).
fn det_mod_plain(g: &Graph, p: u64) -> u64 {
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
/// # References
///
/// - Kind: textbook. Method: `docs/methods/trees.md#spanning_tree_count`
/// - Biggs, Algebraic Graph Theory: locator missing; read: none; role: formula
/// - Godsil, Algebraic Combinatorics: locator missing; read: none; role: formula
/// - Gap: no source was read (read: none); the method is named in Biggs and Godsil; closed when a source is read and its locator is written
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
    use super::{
        PRIMES, det_mod, det_mod_plain, inv_mod, mul_mod, pow_mod, pow_mod_plain,
        spanning_tree_count,
    };
    use crate::error::Error;
    use crate::graph::Graph;

    #[test]
    fn zero_exponent_and_small_prime_pivoting() {
        assert_eq!(pow_mod(3, 0, 5), 1);
        // Cayley's formula gives 4^(4-2) trees for these prime moduli.
        let g = Graph::complete(4).unwrap();
        for p in [5, 7] {
            assert_eq!(det_mod(&g, p), 4_u64.pow(2) % p);
        }
        // Two triangles sharing one vertex have 3 * 3 spanning trees.
        // Modulo seven, the leading 2x2 minor vanishes and forces a swap.
        let butterfly =
            Graph::from_edges(5, &[[0, 1], [1, 2], [2, 0], [2, 3], [3, 4], [4, 2]]).unwrap();
        for p in [5, 7, 11] {
            assert_eq!(det_mod(&butterfly, p), (3 * 3) % p);
        }
        for n in 2..=8 {
            let path = Graph::path(n).unwrap();
            for p in [3, 5, 7] {
                assert_eq!(det_mod(&path, p), 1);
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

    /// A step of a 64-bit linear congruential generator (test input only).
    fn next(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state
    }

    /// Checks the held arithmetic of one odd modulus against the plain product.
    fn check_modulus(p: u64, state: &mut u64) {
        for _ in 0..16 {
            let a = next(state) % p;
            let e = next(state);
            assert_eq!(pow_mod(a, e, p), pow_mod_plain(a, e, p));
            let f = super::Mont::new(p);
            let b = next(state) % p;
            let product = u64::try_from(u128::from(a) * u128::from(b) % u128::from(p));
            assert_eq!(
                f.value_of(f.mul(f.to_mont(a), f.to_mont(b))),
                product.unwrap_or(0)
            );
        }
    }

    /// Kept benchmark of the plain and the held power: `cargo test --release -- --ignored --nocapture bench_pow_mod`.
    /// The values are integers, so the f32/f64 comparison does not apply: the two forms must be bit-equal.
    #[test]
    #[cfg(feature = "std")]
    #[ignore = "benchmark"]
    fn bench_pow_mod() {
        use std::time::Instant;
        let p = 4_611_686_018_427_387_847_u64;
        let mut state = 7_u64;
        let inputs: Vec<(u64, u64)> = (0..200_000)
            .map(|_| (next(&mut state) % p, next(&mut state)))
            .collect();
        let t0 = Instant::now();
        let x: u64 = inputs
            .iter()
            .fold(0, |s, &(a, e)| s ^ pow_mod_plain(a, e, p));
        let plain = t0.elapsed();
        let t1 = Instant::now();
        let y: u64 = inputs.iter().fold(0, |s, &(a, e)| s ^ pow_mod(a, e, p));
        let held = t1.elapsed();
        assert_eq!(x, y);
        println!(
            "plain {plain:?} montgomery {held:?} ratio {:.2}",
            plain.as_secs_f64() / held.as_secs_f64()
        );
    }

    #[test]
    fn montgomery_matches_plain_for_odd_moduli() {
        let mut state = 0x5eed_u64;
        // Odd moduli of every bit length from 2 to 63 (eight each), and the largest primes.
        for bits in 2..=63_u32 {
            for _ in 0..8 {
                let mask = (1_u64 << bits) - 1;
                let high = 1_u64 << (bits - 1);
                check_modulus((next(&mut state) & mask | high | 1).max(3), &mut state);
            }
        }
        for p in PRIMES {
            check_modulus(p, &mut state);
        }
        check_modulus(PRIMES[0] - 2, &mut state);
        // Even moduli keep the plain code, and the zero exponent gives one.
        assert_eq!(pow_mod(3, 5, 10), pow_mod_plain(3, 5, 10));
        assert_eq!(pow_mod(7, 0, PRIMES[0]), 1);
    }

    #[test]
    fn montgomery_determinant_matches_plain() {
        for n in 2..=12 {
            let graphs = [
                Graph::complete(n).unwrap(),
                Graph::cycle(n.max(3)).unwrap(),
                Graph::path(n).unwrap(),
            ];
            for g in &graphs {
                for p in PRIMES {
                    assert_eq!(det_mod(g, p), det_mod_plain(g, p));
                }
            }
        }
        let petersen = Graph::petersen();
        for p in PRIMES {
            assert_eq!(det_mod(&petersen, p), det_mod_plain(&petersen, p));
        }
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
