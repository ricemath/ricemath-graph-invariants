//! The exact result types: an integer polynomial in one variable ([`IntPoly`]) and the Tutte
//! polynomial in two variables ([`TuttePoly`]).
//!
//! Design point C4 (`PLAN.md`). Both are fixed-size arrays (no allocation). The coefficients
//! above the degree are 0, so two polynomials are equal exactly when `==` says so. The
//! function rows fill them with the crate-internal setters; users read them.

use crate::error::{Error, invalid, overflow};
use crate::graph::MAX_VERTICES;

/// The largest edge count that the Tutte polynomial of the module [`tutte`](crate::tutte) accepts.
pub const MAX_TUTTE_EDGES: usize = 24;

/// The number of coefficients an [`IntPoly`] can hold (degree at most `MAX_VERTICES`).
const POLY_LEN: usize = MAX_VERTICES + 1;

/// The number of coefficients per variable a [`TuttePoly`] can hold.
const TUTTE_LEN: usize = MAX_TUTTE_EDGES + 1;

/// A polynomial with `i128` coefficients and degree at most [`MAX_VERTICES`].
///
/// The zero polynomial has degree 0 and the one coefficient 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IntPoly {
    coeffs: [i128; POLY_LEN],
    len: usize,
}

impl IntPoly {
    /// The zero polynomial.
    pub(crate) fn zero() -> Self {
        Self {
            coeffs: [0; POLY_LEN],
            len: 1,
        }
    }

    /// The polynomial with the coefficients `c` (of `x^0` first).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `c` when `c` has more than `MAX_VERTICES + 1` values.
    ///
    /// # Example
    ///
    /// ```
    /// let p = ricemath_graph_invariants::IntPoly::from_coefficients(&[0, -1, 1]).unwrap();
    /// assert_eq!((p.degree(), p.evaluate(3)), (2, Ok(6)));
    /// ```
    pub fn from_coefficients(c: &[i128]) -> Result<Self, Error> {
        if c.len() > POLY_LEN {
            return Err(invalid("c", "has more than MAX_VERTICES + 1 values"));
        }
        let mut p = Self::zero();
        for (k, &v) in c.iter().enumerate() {
            p.set(k, v);
        }
        Ok(p)
    }

    /// Sets the coefficient of `x^k` (`k <= MAX_VERTICES`; a larger `k` is ignored).
    pub(crate) fn set(&mut self, k: usize, v: i128) {
        if let Some(c) = self.coeffs.get_mut(k) {
            *c = v;
        }
        self.len = self
            .coeffs
            .iter()
            .rposition(|&c| c != 0)
            .map_or(1, |d| d + 1);
    }

    /// The coefficients of `x^0` up to `x^degree`.
    #[must_use]
    pub fn coefficients(&self) -> &[i128] {
        self.coeffs.get(..self.len).unwrap_or(&[])
    }

    /// The coefficient of `x^k` (0 above the degree).
    #[must_use]
    pub fn coefficient(&self, k: usize) -> i128 {
        self.coeffs.get(k).copied().unwrap_or(0)
    }

    /// The degree (0 for a constant and for the zero polynomial).
    #[must_use]
    pub fn degree(&self) -> usize {
        self.len - 1
    }

    /// The value at the integer `x` (Horner's rule in checked `i128` arithmetic).
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a step of Horner's rule does not fit `i128`.
    pub fn evaluate(&self, x: i128) -> Result<i128, Error> {
        self.coefficients()
            .iter()
            .rev()
            .try_fold(0_i128, |acc, &c| {
                acc.checked_mul(x)
                    .and_then(|v| v.checked_add(c))
                    .ok_or_else(overflow)
            })
    }
}

/// The Tutte polynomial `T(x, y) = sum t_ij x^i y^j` of a graph with at most
/// [`MAX_TUTTE_EDGES`] edges; the coefficients are counts (`u64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TuttePoly {
    coeffs: [[u64; TUTTE_LEN]; TUTTE_LEN],
    dx: usize,
    dy: usize,
}

impl TuttePoly {
    /// The zero polynomial.
    pub(crate) fn zero() -> Self {
        Self {
            coeffs: [[0; TUTTE_LEN]; TUTTE_LEN],
            dx: 0,
            dy: 0,
        }
    }

    /// The polynomial with the coefficients `c`, row-major: `c[i (dy + 1) + j]` is the
    /// coefficient of `x^i y^j` for `i <= dx`, `j <= dy` (the layout of the fixtures).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `c` when `dx` or `dy` is above `MAX_TUTTE_EDGES` or `c` does
    /// not hold `(dx + 1) (dy + 1)` values.
    ///
    /// # Example
    ///
    /// ```
    /// use ricemath_graph_invariants::TuttePoly;
    /// let t = TuttePoly::from_coefficients(2, 1, &[0, 1, 1, 0, 1, 0]).unwrap(); // x^2 + x + y
    /// assert_eq!(t.evaluate(1, 1), Ok(3));
    /// ```
    pub fn from_coefficients(dx: usize, dy: usize, c: &[u64]) -> Result<Self, Error> {
        if dx > MAX_TUTTE_EDGES || dy > MAX_TUTTE_EDGES || c.len() != (dx + 1) * (dy + 1) {
            return Err(invalid("c", "does not match the degrees"));
        }
        let mut t = Self::zero();
        for (k, &v) in c.iter().enumerate() {
            t.add(k / (dy + 1), k % (dy + 1), v)?;
        }
        Ok(t)
    }

    /// Adds `v` to the coefficient of `x^i y^j`.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when `i` or `j` is above `MAX_TUTTE_EDGES` or the sum does not fit
    /// `u64`.
    pub(crate) fn add(&mut self, i: usize, j: usize, v: u64) -> Result<(), Error> {
        let c = self.coeffs.get_mut(i).and_then(|row| row.get_mut(j));
        let c = c.ok_or_else(overflow)?;
        *c = c.checked_add(v).ok_or_else(overflow)?;
        if *c != 0 {
            self.dx = self.dx.max(i);
            self.dy = self.dy.max(j);
        }
        Ok(())
    }

    /// The coefficient of `x^i y^j` (0 outside the degrees).
    #[must_use]
    pub fn coefficient(&self, i: usize, j: usize) -> u64 {
        self.coeffs
            .get(i)
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0)
    }

    /// The largest power of `x` with a nonzero coefficient (0 for a constant).
    #[must_use]
    pub fn x_degree(&self) -> usize {
        self.dx
    }

    /// The largest power of `y` with a nonzero coefficient (0 for a constant).
    #[must_use]
    pub fn y_degree(&self) -> usize {
        self.dy
    }

    /// The value at the integers `(x, y)` (checked `i128` arithmetic).
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a step does not fit `i128`.
    pub fn evaluate(&self, x: i128, y: i128) -> Result<i128, Error> {
        let mut acc = 0_i128;
        for i in (0..=self.dx).rev() {
            let mut row = 0_i128;
            for j in (0..=self.dy).rev() {
                let c = i128::from(self.coefficient(i, j));
                row = row
                    .checked_mul(y)
                    .and_then(|v| v.checked_add(c))
                    .ok_or_else(overflow)?;
            }
            acc = acc
                .checked_mul(x)
                .and_then(|v| v.checked_add(row))
                .ok_or_else(overflow)?;
        }
        Ok(acc)
    }
}

#[cfg(test)]
mod tests {
    use super::{IntPoly, MAX_TUTTE_EDGES, TuttePoly};
    use crate::error::Error;
    use crate::graph::MAX_VERTICES;

    #[test]
    fn int_poly() {
        let p = IntPoly::from_coefficients(&[0, -2, 3, -1]).unwrap();
        assert_eq!(p.coefficients(), &[0, -2, 3, -1]);
        assert_eq!((p.degree(), p.coefficient(2), p.coefficient(40)), (3, 3, 0));
        assert_eq!(p.evaluate(3), Ok(-6));
        let z = IntPoly::from_coefficients(&[0, 0]).unwrap();
        assert_eq!((z.degree(), z.coefficients()), (0, &[0_i128][..]));
        assert_eq!(z, IntPoly::zero());
        let mut q = IntPoly::zero();
        q.set(MAX_VERTICES, 1);
        q.set(MAX_VERTICES + 1, 1);
        assert_eq!(q.degree(), MAX_VERTICES);
        assert!(matches!(q.evaluate(1 << 4), Err(Error::NoValue { .. })));
        assert!(IntPoly::from_coefficients(&[1; MAX_VERTICES + 2]).is_err());
    }

    #[test]
    fn tutte_poly() {
        let mut t = TuttePoly::zero(); // the triangle: x^2 + x + y
        t.add(2, 0, 1).unwrap();
        t.add(1, 0, 1).unwrap();
        t.add(0, 1, 1).unwrap();
        assert_eq!((t.x_degree(), t.y_degree()), (2, 1));
        assert_eq!(t.evaluate(1, 1), Ok(3));
        assert_eq!(t.evaluate(2, 2), Ok(8));
        assert_eq!((t.coefficient(1, 0), t.coefficient(30, 0)), (1, 0));
        assert!(t.add(MAX_TUTTE_EDGES + 1, 0, 1).is_err());
        assert!(t.add(0, 0, u64::MAX).is_ok() && t.add(0, 0, 1).is_err());
        t.add(0, MAX_TUTTE_EDGES, 1).unwrap();
        let u = TuttePoly::from_coefficients(1, 0, &[0, 1]).unwrap();
        assert_eq!((u.x_degree(), u.evaluate(5, 7)), (1, Ok(5)));
        assert!(TuttePoly::from_coefficients(1, 1, &[1]).is_err());
        assert!(TuttePoly::from_coefficients(MAX_TUTTE_EDGES + 1, 0, &[0; 26]).is_err());
        assert!(t.evaluate(i128::MAX, 2).is_err());
    }
}
