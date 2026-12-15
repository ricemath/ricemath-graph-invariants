//! Tests for mutants of `trees`, `independence` and related modules that earlier tests missed.
//! Reference values come from exact mathematics (Cayley's formula, brute force on subsets).

use ricemath_graph_invariants::families::labeled_tree_count;
use ricemath_graph_invariants::independence::independent_domination_number;
use ricemath_graph_invariants::{Error, Graph, spanning_tree_count};

#[test]
fn spanning_trees_of_complete_graphs_above_the_first_prime() -> Result<(), Error> {
    // Cayley: K_n has n^(n-2) spanning trees. From n = 17 the count is above the first prime,
    // so the Garner step must combine residues that differ; the results need no wrap.
    let mut checked = 0;
    for n in 17..=28 {
        let g = Graph::complete(n)?;
        let expected = u128::try_from(n)
            .ok()
            .and_then(|b| b.checked_pow(u32::try_from(n - 2).ok()?));
        assert_eq!(spanning_tree_count(&g)?, expected.unwrap_or(0));
        checked += 1;
    }
    assert_eq!(checked, 12);
    assert_eq!(
        labeled_tree_count(20)?,
        spanning_tree_count(&Graph::complete(20)?)?
    );
    Ok(())
}

/// The least size of an independent dominating set, by trying every vertex subset.
fn brute_independent_domination(n: usize, adj: &[u32]) -> usize {
    let mut best = n;
    for s in 0_u32..(1 << n) {
        let mut dominated = s;
        let mut independent = true;
        for v in 0..n {
            if s >> v & 1 == 1 {
                let nb = adj.get(v).copied().unwrap_or(0);
                if nb & s != 0 {
                    independent = false;
                }
                dominated |= nb;
            }
        }
        if independent && dominated == (1 << n) - 1 {
            best = best.min(s.count_ones() as usize);
        }
    }
    best
}

#[test]
fn independent_domination_matches_brute_force_on_all_small_graphs() -> Result<(), Error> {
    for n in 1..=6_usize {
        let pairs: Vec<(usize, usize)> = (0..n)
            .flat_map(|u| (u + 1..n).map(move |v| (u, v)))
            .collect();
        for mask in 0_u32..(1 << pairs.len()) {
            let mut g = Graph::empty(n)?;
            let mut adj = vec![0_u32; n];
            for (k, &(u, v)) in pairs.iter().enumerate() {
                if mask >> k & 1 == 1 {
                    g = g.with_edge(u, v);
                    adj[u] |= 1 << v;
                    adj[v] |= 1 << u;
                }
            }
            assert_eq!(
                independent_domination_number(&g),
                brute_independent_domination(n, &adj),
                "n = {n}, edge mask = {mask}"
            );
        }
    }
    Ok(())
}
