//! The numbers of graphs and trees on `n` vertices, labeled and unlabeled.
//!
//! Status: planned. Row `GRAPH-FAMILY-COUNTS` writes this module and its test file `tests/families.rs`, and sets
//! `status: implemented` in `spec/families.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn labeled_graph_count(n: usize) -> Result<u128, Error>
//! pub fn connected_labeled_graph_count(n: usize) -> Result<u128, Error>
//! pub fn labeled_tree_count(n: usize) -> Result<u128, Error>
//! pub fn unlabeled_graph_count(n: usize) -> Result<u128, Error>
//! pub fn unlabeled_tree_count(n: usize) -> Result<u128, Error>
//! ```
//!
//! Inputs and output: `n` vertices, `n = 0` gives 1 in every function (as in the OEIS
//! sequences A006125, A001187, A000272, A000088, A000055). The largest `n` of each function is
//! fixed (the result and every intermediate value of the method below fit `u128`):
//! `labeled_graph_count` 16, `connected_labeled_graph_count` 16, `labeled_tree_count` 28,
//! `unlabeled_graph_count` 16, `unlabeled_tree_count` 84. A larger `n` is
//! `Error::InvalidInput` with the name `"n"`.
//!
//! Method (checked `u128` arithmetic; an overflow cannot happen inside the limits):
//!
//! ```text
//! labeled_graph_count:            g_n = 2^(n (n-1) / 2)
//! connected_labeled_graph_count:  c_n = g_n - sum_{k=1}^{n-1} C(n-1, k-1) c_k g_(n-k)
//! labeled_tree_count:             n^(n-2) (1 for n = 0, 1)
//! unlabeled_graph_count:          (sum over the partitions lambda of n of
//!                                   (n! / z_lambda) 2^(e(lambda))) / n!,
//!     z_lambda = prod_k k^(m_k) m_k!, e(lambda) = sum_i floor(l_i / 2) + sum_{i<j} gcd(l_i, l_j)
//!     (partitions in decreasing lexicographic order; the running sum stays below 2^128 for n <= 16)
//! unlabeled_tree_count:           rooted trees r_1 = 1,
//!     r_(m+1) = (sum_{k=1}^{m} (sum_{d | k} d r_d) r_(m-k+1)) / m;
//!     t_n = r_n - (sum_{i=1}^{n-1} r_i r_(n-i) - [n even] r_(n/2)) / 2
//! ```
//!
//! Use stack arrays for `c`, `r` and the partition (no allocation).
