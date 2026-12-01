//! The Tutte polynomial of a graph with at most `MAX_TUTTE_EDGES` edges.
//!
//! Status: planned. Row `TUTTE-POLYNOMIAL` writes this module and its test file `tests/tutte.rs`, and sets
//! `status: implemented` in `spec/tutte.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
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
