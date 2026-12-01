//! The exact characteristic polynomials of the adjacency matrix and of the Laplacian.
//!
//! Status: planned. Row `CHARACTERISTIC-POLYNOMIALS` writes this module and its test file `tests/charpoly.rs`, and sets
//! `status: implemented` in `spec/charpoly.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error>
//! pub fn laplacian_characteristic_polynomial(g: &Graph) -> Result<IntPoly, Error>
//! ```
//!
//! Output: `det(x I - M)` as an `IntPoly` (coefficients from `x^0` up; monic of degree `n`); the
//! graph with no vertex gives the constant 1. `M` is the adjacency matrix `A` or the Laplacian
//! `L = D - A` (integer entries).
//!
//! Method (the error rows of the fixtures follow it: keep it):
//!
//! ```text
//! Faddeev-LeVerrier in i128, every +, - and * checked (an overflow is Error::NoValue):
//! c_n = 1; M_0 = 0 (n x n)
//! for k = 1..=n:
//!     M_k = M * M_(k-1) + c_(n-k+1) I          (products summed over t ascending)
//!     c_(n-k) = -trace(M * M_k) / k            (an exact division)
//! ```
//!
//! Use stack arrays `[[i128; MAX_VERTICES]; MAX_VERTICES]` (no allocation) and set the result
//! with `IntPoly::set` (crate-internal). Three Laplacian rows of 32 vertices (`K_32`, `K_16,16`
//! and a dense random graph) are `NoValue` rows in the fixtures.
