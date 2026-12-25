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
    /// # Usage
    ///
    /// To build an expected value to compare with a result; the invariant functions return a
    /// filled [`IntPoly`] themselves. `c` is in ascending powers (`c[k]` goes with `x^k`), at
    /// most `MAX_VERTICES + 1` (33) values. A common mistake is to give the leading coefficient
    /// first. Trailing zeros do not raise the degree.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `c` when `c` has more than `MAX_VERTICES + 1` values.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::IntPoly;
    /// let p = IntPoly::from_coefficients(&[0, -1, 1]).unwrap(); // x^2 - x
    /// assert_eq!((p.degree(), p.evaluate(3)), (2, Ok(6)));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficients`]: the inverse, reads the values back.
    /// - [`TuttePoly::from_coefficients`]: the form in two variables.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#intpolyfrom_coefficients`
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
    ///
    /// # Usage
    ///
    /// To read or compare all coefficients at once; use [`Self::coefficient`] for one power.
    /// The slice is in ascending powers and has `degree + 1` values. The zero polynomial gives
    /// `[0]`, not an empty slice. Do not read index 0 as the leading coefficient.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::IntPoly;
    /// let p = IntPoly::from_coefficients(&[2, 0, 1, 0]).unwrap();
    /// assert_eq!(p.coefficients(), &[2, 0, 1]);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficient`]: one power, 0 above the degree.
    /// - [`Self::from_coefficients`]: the inverse.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#intpoly-accessors`
    #[must_use]
    pub fn coefficients(&self) -> &[i128] {
        self.coeffs.get(..self.len).unwrap_or(&[])
    }

    /// The coefficient of `x^k` (0 above the degree).
    ///
    /// # Usage
    ///
    /// To read one power `x^k`; use [`Self::coefficients`] for all of them. `k` is any `usize`:
    /// a power above the degree gives 0, not an error. A common mistake is to count `k` down
    /// from the leading term; `k` is the exponent.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::IntPoly;
    /// let p = IntPoly::from_coefficients(&[0, -1, 1]).unwrap();
    /// assert_eq!((p.coefficient(1), p.coefficient(40)), (-1, 0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficients`]: all powers as a slice.
    /// - [`TuttePoly::coefficient`]: the form in two variables.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#intpoly-accessors`
    #[must_use]
    pub fn coefficient(&self, k: usize) -> i128 {
        self.coeffs.get(k).copied().unwrap_or(0)
    }

    /// The degree (0 for a constant and for the zero polynomial).
    ///
    /// # Usage
    ///
    /// To size a loop over the powers or to check a result. The value is 0 to `MAX_VERTICES`
    /// (32). The zero polynomial and a nonzero constant both give 0: test
    /// [`Self::coefficients`] against `[0]` to tell them apart.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::IntPoly;
    /// let p = IntPoly::from_coefficients(&[1, 0, 3, 0]).unwrap();
    /// assert_eq!(p.degree(), 2);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficients`]: the `degree + 1` values.
    /// - [`TuttePoly::x_degree`]: the degree in `x` of a Tutte polynomial.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#intpoly-accessors`
    #[must_use]
    pub fn degree(&self) -> usize {
        self.len - 1
    }

    /// The value at the integer `x` (Horner's rule in checked `i128` arithmetic).
    ///
    /// # Usage
    ///
    /// To get the value at an integer point, for example the number of colorings from a
    /// chromatic polynomial. `x` is any `i128`; for other number types, run your own loop over
    /// [`Self::coefficients`]. A large `x` or degree can overflow; check the result, because an
    /// intermediate step that does not fit is an error even if later terms would cancel.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a step of Horner's rule does not fit `i128`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::IntPoly;
    /// let p = IntPoly::from_coefficients(&[0, -1, 1]).unwrap(); // x^2 - x
    /// assert_eq!(p.evaluate(5), Ok(20));
    /// assert!(p.evaluate(i128::MAX).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// - [`TuttePoly::evaluate`]: the value at a point `(x, y)`.
    /// - [`chromatic_polynomial`](crate::chromatic_polynomial): a source of polynomials to evaluate.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#intpolyevaluate`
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
    /// # Usage
    ///
    /// To build an expected value; [`tutte_polynomial`](crate::tutte_polynomial) returns a filled
    /// [`TuttePoly`] itself. `dx` and `dy` are at most [`MAX_TUTTE_EDGES`] (24) and `c` holds
    /// `(dx + 1) (dy + 1)` counts. A common mistake is a column-major `c`: the `y` index runs
    /// fastest. [`Self::x_degree`] can be below `dx` when the top coefficients are 0.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] `c` when `dx` or `dy` is above `MAX_TUTTE_EDGES` or `c` does
    /// not hold `(dx + 1) (dy + 1)` values.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::TuttePoly;
    /// let t = TuttePoly::from_coefficients(2, 1, &[0, 1, 1, 0, 1, 0]).unwrap(); // x^2 + x + y
    /// assert_eq!(t.evaluate(1, 1), Ok(3));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::coefficient`]: reads one value back.
    /// - [`IntPoly::from_coefficients`]: the form in one variable.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#tuttepolyfrom_coefficients`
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
    ///
    /// # Usage
    ///
    /// To read the count that goes with `x^i y^j`; use [`Self::evaluate`] for a value of the
    /// whole polynomial. `i` and `j` are any `usize`; outside the degrees the result is 0, not
    /// an error. A common mistake is to swap `i` (power of `x`) and `j` (power of `y`).
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::{Graph, tutte_polynomial};
    /// let t = tutte_polynomial(&Graph::cycle(3).unwrap()).unwrap(); // x^2 + x + y
    /// assert_eq!((t.coefficient(2, 0), t.coefficient(0, 1), t.coefficient(9, 9)), (1, 1, 0));
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::x_degree`] and [`Self::y_degree`]: the ranges to loop over.
    /// - [`IntPoly::coefficient`]: the form in one variable.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#tuttepoly-accessors`
    #[must_use]
    pub fn coefficient(&self, i: usize, j: usize) -> u64 {
        self.coeffs
            .get(i)
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0)
    }

    /// The largest power of `x` with a nonzero coefficient (0 for a constant).
    ///
    /// # Usage
    ///
    /// To bound a loop over the powers of `x`. The value is 0 to [`MAX_TUTTE_EDGES`] (24). It is
    /// the largest power with a nonzero coefficient, not a total degree; a constant gives 0.
    /// Loop with `0..=t.x_degree()` (inclusive), not `0..t.x_degree()`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::{Graph, tutte_polynomial};
    /// let t = tutte_polynomial(&Graph::path(4).unwrap()).unwrap(); // x^3
    /// assert_eq!(t.x_degree(), 3);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::y_degree`]: the same for `y`.
    /// - [`IntPoly::degree`]: the form in one variable.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#tuttepoly-accessors`
    #[must_use]
    pub fn x_degree(&self) -> usize {
        self.dx
    }

    /// The largest power of `y` with a nonzero coefficient (0 for a constant).
    ///
    /// # Usage
    ///
    /// To bound a loop over the powers of `y`. The value is 0 to [`MAX_TUTTE_EDGES`] (24). It is
    /// the largest power with a nonzero coefficient, not a total degree; a constant gives 0.
    /// Loop with `0..=t.y_degree()` (inclusive), not `0..t.y_degree()`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::{Graph, tutte_polynomial};
    /// let t = tutte_polynomial(&Graph::cycle(3).unwrap()).unwrap(); // x^2 + x + y
    /// assert_eq!(t.y_degree(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::x_degree`]: the same for `x`.
    /// - [`Self::coefficient`]: the value at one pair of powers.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#tuttepoly-accessors`
    #[must_use]
    pub fn y_degree(&self) -> usize {
        self.dy
    }

    /// The value at the integers `(x, y)` (checked `i128` arithmetic).
    ///
    /// # Usage
    ///
    /// To get `T(x, y)` at integers, for example `T(1, 1)` (spanning trees of a connected
    /// graph) or `T(2, 2)` (`2^m` for `m` edges); use [`Self::coefficient`] for one term. `x`
    /// and `y` are any `i128`. Common mistakes: swapped arguments, and reading `T(1, 1)` as
    /// the tree count of a graph that is not connected.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when a step does not fit `i128`.
    ///
    /// # Citation
    ///
    /// No spec in `spec/` covers this shared-API item; citation status: none (no source is cited).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_graph_invariants::{Graph, tutte_polynomial};
    /// let t = tutte_polynomial(&Graph::cycle(3).unwrap()).unwrap();
    /// assert_eq!((t.evaluate(1, 1), t.evaluate(2, 2)), (Ok(3), Ok(8)));
    /// ```
    ///
    /// # See also
    ///
    /// - [`IntPoly::evaluate`]: the form in one variable.
    /// - [`spanning_tree_count`](crate::spanning_tree_count): the tree count without the polynomial.
    ///
    /// # References
    ///
    /// - Kind: definition. Method: `docs/methods/poly.md#tuttepolyevaluate`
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
