//! The matching polynomial and the number of perfect matchings of a graph.
//!
//! Status: planned. Row `MATCHING-POLYNOMIAL` writes this module and its test file `tests/matching.rs`, and sets
//! `status: implemented` in `spec/matching.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn matching_polynomial(g: &Graph) -> IntPoly
//! pub fn perfect_matching_count(g: &Graph) -> u128
//! ```
//!
//! Output: `matching_polynomial` gives `mu(G, x) = sum_k (-1)^k m_k x^(n - 2k)`, `m_k` the number of
//! matchings of `k` edges (an `IntPoly`, coefficients from `x^0` up, monic of degree `n`; the
//! graph with no vertex gives 1). `perfect_matching_count` gives `m_(n/2)` for even `n` and 0
//! for odd `n` (1 for the graph with no vertex).
//!
//! Method (vertex sets as `u32` bitsets; `g.neighbors(v)` gives the neighbours):
//!
//! ```text
//! mu(S) = x mu(S - v) - sum over u in N(v) & S of mu(S - v - u),  mu(empty) = 1,  v = lowest of S
//! pm(S) = sum over u in N(v) & S of pm(S - v - u),                pm(empty) = 1,  v = lowest of S
//! ```
//!
//! Recursion depth is at most `n`; each frame holds one `IntPoly` (no allocation). The
//! coefficients fit `i128` and the perfect matching count fits `u128` for 32 vertices.
