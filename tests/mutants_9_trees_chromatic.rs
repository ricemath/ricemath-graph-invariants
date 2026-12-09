//! Tests that kill the mutants of `src/trees.rs` not caught before
//! (see `docs/mutants/9-trees-chromatic.md`).
//!
//! The reference values are exact mathematics: Cayley's formula `tau(K_n) = n^(n-2)` and the
//! complete bipartite count `tau(K_{a,b}) = a^(b-1) b^(a-1)`.

use ricemath_graph_invariants::{Graph, spanning_tree_count};

/// `base^exp` in `u128`; every call here stays below `u128::MAX`.
fn power(base: u128, exp: u32) -> u128 {
    base.pow(exp)
}

/// Counts above the three Garner primes (about `2^62`) make the three residues differ, so the
/// Garner reconstruction in `spanning_tree_count` must take the subtraction branches with a
/// residue modulo the first prime above the residue modulo the second prime.
#[test]
fn cayley_formula_for_complete_graphs_up_to_order_28() {
    for n in 2..=28_usize {
        let g = Graph::complete(n).unwrap();
        let exp = u32::try_from(n - 2).unwrap();
        let expected = power(u128::try_from(n).unwrap(), exp);
        assert_eq!(spanning_tree_count(&g).unwrap(), expected, "K_{n}");
    }
}

#[test]
fn complete_bipartite_counts_above_the_primes() {
    for a in 1..=16_usize {
        for b in a..=16_usize {
            let g = Graph::complete_bipartite(a, b).unwrap();
            let ua = u128::try_from(a).unwrap();
            let ub = u128::try_from(b).unwrap();
            let expected = power(ua, u32::try_from(b - 1).unwrap())
                .checked_mul(power(ub, u32::try_from(a - 1).unwrap()))
                .unwrap();
            assert_eq!(spanning_tree_count(&g).unwrap(), expected, "K_{{{a},{b}}}");
        }
    }
}
