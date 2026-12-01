//! The independence and clique polynomials and numbers of a graph.
//!
//! Status: planned. Row `INDEPENDENCE-AND-CLIQUE-POLYNOMIALS` writes this module and its test file `tests/independence.rs`, and sets
//! `status: implemented` in `spec/independence.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn independence_polynomial(g: &Graph) -> IntPoly
//! pub fn clique_polynomial(g: &Graph) -> IntPoly
//! pub fn independence_number(g: &Graph) -> usize
//! pub fn clique_number(g: &Graph) -> usize
//! ```
//!
//! Output: `independence_polynomial` gives `I(G, x) = sum_k i_k x^k`, `i_k` the number of independent
//! sets of `k` vertices (`i_0 = 1`); `clique_polynomial` the same count for cliques (the
//! independence polynomial of `g.complement()`); `independence_number` and `clique_number` are
//! the degrees of these polynomials (0 for the graph with no vertex).
//!
//! Method (vertex sets as `u32` bitsets):
//!
//! ```text
//! I(S) = I(S - v) + x I(S - v - N(v)),  I(empty) = 1,  v = lowest of S
//! ```
//!
//! Recursion depth is at most `n`; each frame holds one `IntPoly` (no allocation). The numbers
//! may come from the polynomials (`IntPoly::degree`).
