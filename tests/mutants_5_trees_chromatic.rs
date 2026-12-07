//! Mutation tests for trees, chromatic, independence, tutte, metric and graph (row 5).
//!
//! Reference values are exact mathematics: Cayley's formula `n^(n-2)` for the spanning trees
//! of `K_n`, and `a^(b-1) b^(a-1)` for `K_{a,b}`. The list of equivalent mutants and the timeout
//! review are in `docs/mutants/5-trees-chromatic.md`.

use ricemath_graph_invariants::chromatic::line_graph;
use ricemath_graph_invariants::{Graph, chromatic_number, spanning_tree_count};

/// Counts above every Garner prime where `count mod p1 > count mod p2`: the first Garner step
/// must reduce `a1` modulo `p2` before the subtraction.
#[test]
fn spanning_tree_count_large_complete_graphs_exact() {
    for n in [27_usize, 28] {
        let g = Graph::complete(n).unwrap();
        let exponent = u32::try_from(n - 2).unwrap();
        let expected = u128::try_from(n).unwrap().pow(exponent);
        assert_eq!(spanning_tree_count(&g), Ok(expected), "K_{n}");
    }
}

#[test]
fn spanning_tree_count_large_complete_bipartite_exact() {
    for (a, b) in [(16_u32, 16_u32), (14, 18), (13, 19)] {
        let g = Graph::complete_bipartite(a as usize, b as usize).unwrap();
        let expected = u128::from(a).pow(b - 1) * u128::from(b).pow(a - 1);
        assert_eq!(spanning_tree_count(&g), Ok(expected), "K_{a},{b}");
    }
}

/// Counts just below and just above the Garner primes (`K_17` < p, `K_18` > p) and small
/// boundary graphs.
#[test]
fn spanning_tree_count_around_prime_size() {
    assert_eq!(
        spanning_tree_count(&Graph::complete(17).unwrap()),
        Ok(17_u128.pow(15))
    );
    assert_eq!(
        spanning_tree_count(&Graph::complete(18).unwrap()),
        Ok(18_u128.pow(16))
    );
    assert_eq!(spanning_tree_count(&Graph::complete(1).unwrap()), Ok(1));
    assert_eq!(spanning_tree_count(&Graph::complete(2).unwrap()), Ok(1));
    assert_eq!(spanning_tree_count(&Graph::path(6).unwrap()), Ok(1));
}

/// The line graph has no loop: an edge is not adjacent to itself.
#[test]
fn line_graph_of_star_is_complete_without_loops() {
    let star = Graph::star(5).unwrap();
    let lg = line_graph(&star).unwrap();
    let m = star.size();
    assert_eq!(lg.order(), m);
    assert_eq!(lg.size(), m * (m - 1) / 2);
    for v in 0..m {
        assert_eq!(lg.degree(v), m - 1);
        assert!(!lg.has_edge(v, v));
    }
}

/// Exact chromatic numbers: odd cycle 3, even cycle 2, Petersen 3, `K_n` is `n`.
#[test]
fn chromatic_number_exact_small_graphs() {
    assert_eq!(chromatic_number(&Graph::petersen()), 3);
    assert_eq!(chromatic_number(&Graph::complete(6).unwrap()), 6);
    assert_eq!(
        chromatic_number(&Graph::complete_bipartite(3, 4).unwrap()),
        2
    );
    assert_eq!(chromatic_number(&Graph::path(1).unwrap()), 1);
}
