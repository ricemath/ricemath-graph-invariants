//! The eigenvalues of a real symmetric matrix of at most `MAX_VERTICES` rows: the cyclic
//! Jacobi method (crate-internal; design point C6 of `PLAN.md`).
//!
//! The method uses only `+`, `-`, `*`, `/` and the square root, which IEEE 754 rounds
//! correctly, so `tools/oracle/mirror.py` repeats it bit for bit and sets the tolerance of
//! each spectrum row. Keep the operation order of this file: the fixture bounds were measured
//! for it.
//!
//! ```text
//! norm2 = sum over i, j (i outer, j inner, ascending) of a_ij^2;  tol = eps^2 norm2
//! repeat at most MAX_SWEEPS times:
//!     off = sum over p < q (p outer, q inner, ascending) of a_pq^2
//!     if off <= tol: return the diagonal, sorted ascending
//!     for p in 0..n, for q in p+1..n: rotate(p, q)
//! Error::NoValue
//!
//! rotate(p, q):  apq = a_pq; if apq == 0: return
//!     theta = (a_qq - a_pp) / (apq + apq)
//!     t = 1/2 / theta                                    if |theta| > 1/eps
//!     t = sign(theta) / (|theta| + sqrt(theta^2 + 1))    else (sign(0) = +1)
//!     c = 1 / sqrt(t^2 + 1); s = t c; tap = t apq
//!     a_pp = a_pp - tap; a_qq = a_qq + tap; a_pq = a_qp = 0
//!     for r in 0..n, r != p, q:  x = c a_rp - s a_rq; y = s a_rp + c a_rq
//!         a_rp = a_pr = x; a_rq = a_qr = y
//! ```
//!
//! A `theta` that overflows to infinity takes the first branch and gives `t = 0`.

use crate::error::{Error, check_out, no_value};
use crate::float::Float;
use crate::graph::MAX_VERTICES;

/// The most sweeps of the Jacobi method before [`Error::NoValue`].
pub(crate) const MAX_SWEEPS: usize = 64;

/// A square matrix of `MAX_VERTICES` rows; a function uses the leading `n x n` block.
pub(crate) type Square<T> = [[T; MAX_VERTICES]; MAX_VERTICES];

/// The entry `(i, j)` (0 out of range).
pub(crate) fn at<T: Float>(a: &Square<T>, i: usize, j: usize) -> T {
    a.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(T::ZERO)
}

/// Sets the entry `(i, j)` (ignored out of range).
pub(crate) fn put<T: Float>(a: &mut Square<T>, i: usize, j: usize, v: T) {
    if let Some(x) = a.get_mut(i).and_then(|row| row.get_mut(j)) {
        *x = v;
    }
}

/// One Jacobi rotation that sets `a_pq` to zero (the module doc gives the steps).
fn rotate<T: Float>(a: &mut Square<T>, n: usize, p: usize, q: usize) {
    let apq = at(a, p, q);
    if apq.abs() <= T::ZERO {
        return;
    }
    let (app, aqq) = (at(a, p, p), at(a, q, q));
    let theta = (aqq - app) / (apq + apq);
    let t = if theta.abs() >= T::ONE / T::EPSILON {
        T::HALF / theta
    } else {
        let sign = if theta >= T::ZERO { T::ONE } else { -T::ONE };
        sign / (theta.abs() + (theta * theta + T::ONE).sqrt())
    };
    let c = T::ONE / (t * t + T::ONE).sqrt();
    let s = t * c;
    let tap = t * apq;
    put(a, p, p, app - tap);
    put(a, q, q, aqq + tap);
    put(a, p, q, T::ZERO);
    put(a, q, p, T::ZERO);
    for r in 0..n {
        if r == p || r == q {
            continue;
        }
        let (arp, arq) = (at(a, r, p), at(a, r, q));
        let x = c * arp - s * arq;
        let y = s * arp + c * arq;
        put(a, r, p, x);
        put(a, p, r, x);
        put(a, r, q, y);
        put(a, q, r, y);
    }
}

/// Sorts a slice ascending (insertion sort; no NaN reaches it).
fn sort<T: Float>(v: &mut [T]) {
    for i in 1..v.len() {
        let mut j = i;
        while j > 0 && v.get(j - 1) > v.get(j) {
            v.swap(j - 1, j);
            j -= 1;
        }
    }
}

/// Writes the `n` eigenvalues of the symmetric matrix `a` (leading `n x n` block) to
/// `out[..n]`, ascending, and returns `n`. `a` is overwritten.
///
/// # Errors
///
/// [`Error::InvalidInput`] `out` when `out.len() < n`; [`Error::NoValue`] when the method
/// does not stop within [`MAX_SWEEPS`] sweeps.
pub(crate) fn symmetric_eigenvalues<T: Float>(
    a: &mut Square<T>,
    n: usize,
    out: &mut [T],
) -> Result<usize, Error> {
    check_out(out, n)?;
    let mut norm2 = T::ZERO;
    for i in 0..n {
        for j in 0..n {
            norm2 = norm2 + at(a, i, j) * at(a, i, j);
        }
    }
    let tol = T::EPSILON * T::EPSILON * norm2;
    for _ in 0..MAX_SWEEPS {
        let mut off = T::ZERO;
        for p in 0..n {
            for q in (p + 1)..n {
                off = off + at(a, p, q) * at(a, p, q);
            }
        }
        if off <= tol {
            for (i, o) in out.iter_mut().enumerate().take(n) {
                *o = at(a, i, i);
            }
            if let Some(head) = out.get_mut(..n) {
                sort(head);
            }
            return Ok(n);
        }
        for p in 0..n {
            for q in (p + 1)..n {
                rotate(a, n, p, q);
            }
        }
    }
    Err(no_value("the Jacobi method did not converge"))
}

#[cfg(test)]
mod tests {
    use super::{Square, put, symmetric_eigenvalues};
    use crate::error::Error;
    use crate::float::Float;
    use crate::graph::MAX_VERTICES;

    #[test]
    fn reciprocal_threshold_rotation_has_exact_bits() {
        // At |theta| = 1/epsilon, the diagonal correction is exactly epsilon/2.
        for sign in [-1.0_f64, 1.0] {
            let mut a = matrix::<f64>(&[&[0.0, 1.0], &[1.0, sign * 2.0 / f64::EPSILON]]);
            super::rotate(&mut a, 2, 0, 1);
            assert_eq!(
                super::at(&a, 0, 0).to_bits(),
                (-sign * f64::EPSILON / 2.0).to_bits()
            );
            assert_eq!(super::at(&a, 0, 1).to_bits(), 0.0_f64.to_bits());
            assert_eq!(super::at(&a, 1, 0).to_bits(), 0.0_f64.to_bits());
        }
        for sign in [-1.0_f32, 1.0] {
            let mut a = matrix::<f32>(&[&[0.0, 1.0], &[1.0, f64::from(sign * 2.0 / f32::EPSILON)]]);
            super::rotate(&mut a, 2, 0, 1);
            assert_eq!(
                super::at(&a, 0, 0).to_bits(),
                (-sign * f32::EPSILON / 2.0).to_bits()
            );
            assert_eq!(super::at(&a, 0, 1).to_bits(), 0.0_f32.to_bits());
            assert_eq!(super::at(&a, 1, 0).to_bits(), 0.0_f32.to_bits());
        }
    }

    #[test]
    fn large_finite_theta_keeps_small_rotation() {
        let mut a = matrix::<f64>(&[&[0.0, 1.0], &[1.0, 2e200]]);
        super::rotate(&mut a, 2, 0, 1);
        // theta^2 overflows, but the reciprocal branch retains a finite
        // negative diagonal correction rather than rounding it to zero.
        let correction = super::at(&a, 0, 0);
        assert!(correction < 0.0 && correction.is_finite());
        assert_eq!(super::at(&a, 0, 1).to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn sorting_preserves_equal_signed_zero_order() {
        let mut values = [0.0_f64, -0.0];
        super::sort(&mut values);
        assert_eq!(values.map(f64::to_bits), [0.0_f64, -0.0].map(f64::to_bits));
    }

    fn matrix<T: Float>(rows: &[&[f64]]) -> Square<T> {
        let mut a = [[T::ZERO; MAX_VERTICES]; MAX_VERTICES];
        for (i, row) in rows.iter().enumerate() {
            for (j, &v) in row.iter().enumerate() {
                put(&mut a, i, j, T::from_f64(v));
            }
        }
        a
    }

    #[test]
    fn two_by_two_and_diagonal() {
        let mut a = matrix::<f64>(&[&[2.0, 1.0], &[1.0, 2.0]]);
        let mut out = [0.0_f64; 3];
        assert_eq!(symmetric_eigenvalues(&mut a, 2, &mut out), Ok(2));
        assert!((out[0] - 1.0).abs() < 1e-15 && (out[1] - 3.0).abs() < 1e-15);
        let mut d = matrix::<f32>(&[&[3.0, 0.0, 0.0], &[0.0, -1.0, 0.0], &[0.0, 0.0, 2.0]]);
        let mut out = [0.0_f32; 3];
        assert_eq!(symmetric_eigenvalues(&mut d, 3, &mut out), Ok(3));
        assert_eq!(
            out.map(f32::to_bits),
            [-1.0_f32, 2.0, 3.0].map(f32::to_bits)
        );
    }

    #[test]
    fn short_output_and_empty_matrix() {
        let mut a = matrix::<f64>(&[&[1.0]]);
        let mut none: [f64; 0] = [];
        assert!(matches!(
            symmetric_eigenvalues(&mut a, 1, &mut none),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(symmetric_eigenvalues(&mut a, 0, &mut none), Ok(0));
    }

    #[test]
    fn tiny_off_diagonal_entry() {
        // theta overflows in f32: the rotation is the identity.
        let mut a = matrix::<f32>(&[&[1.0, 1e-38], &[1e-38, 2.0]]);
        let mut out = [0.0_f32; 2];
        assert_eq!(symmetric_eigenvalues(&mut a, 2, &mut out), Ok(2));
        assert_eq!(out.map(f32::to_bits), [1.0_f32, 2.0].map(f32::to_bits));
    }
}
