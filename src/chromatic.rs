//! The chromatic polynomial and the chromatic number of a graph.
//!
//! Status: planned. Row `CHROMATIC-POLYNOMIAL` writes this module and its test file `tests/chromatic.rs`, and sets
//! `status: implemented` in `spec/chromatic.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn chromatic_polynomial(g: &Graph) -> IntPoly
//! pub fn chromatic_number(g: &Graph) -> usize
//! ```
//!
//! Output: `P(G, k)` as an `IntPoly` (coefficients from `k^0` up; monic of degree `n`; the graph
//! with no vertex gives 1). `chromatic_number` is the smallest `k >= 0` with `P(G, k) > 0` (0
//! for the graph with no vertex), found by evaluating the polynomial at `k = 0, 1, 2, ...`.
//!
//! Method:
//!
//! ```text
//! P(G) = k^n                         when G has no edge
//! P(G) = k (k-1) ... (k-n+1)         when G is complete
//! P(G) = P(G - e) - P(G / e)         else, e = the first edge of g.edges()
//! ```
//!
//! The crate-internal helpers `Graph::without_edge`, `Graph::contract` and `Graph::edges` give
//! `G - e` and `G / e` (contraction merges parallel edges). Recursion depth is at most the edge
//! count; each frame holds one `Graph` and one `IntPoly` (no allocation). The coefficients of a
//! graph of at most 32 vertices fit `i128`. The cost grows exponentially with the edge count: a
//! graph of 20 edges takes well under a second.
