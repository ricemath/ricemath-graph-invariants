//! Tests for mutants of `independence` that earlier tests missed.
//! Reference values come from a brute-force search over vertex subsets.

use ricemath_graph_invariants::independence::independent_domination_number;
use ricemath_graph_invariants::{Error, Graph};

/// The least size of an independent dominating set, by trying every vertex subset.
fn brute(n: usize, adj: &[u32]) -> usize {
    let all = (1_u32 << n) - 1;
    let mut best = n + 1;
    for s in 0..=all {
        let mut dominated = s;
        let mut independent = true;
        for v in 0..n {
            if s >> v & 1 == 1 {
                if adj.get(v).copied().unwrap_or(0) & s != 0 {
                    independent = false;
                }
                dominated |= adj.get(v).copied().unwrap_or(0);
            }
        }
        if independent && dominated == all {
            best = best.min(usize::try_from(s.count_ones()).unwrap_or(0));
        }
    }
    best
}

#[test]
fn independent_domination_matches_brute_force_on_pseudo_random_graphs() -> Result<(), Error> {
    let mut state = 0x9E37_79B9_u32;
    let mut checked = 0;
    for round in 0_u32..600 {
        let n = 2 + usize::try_from(round % 8).unwrap_or(0);
        let mut g = Graph::empty(n)?;
        let mut adj = vec![0_u32; n];
        for u in 0..n {
            for v in (u + 1)..n {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                // Vary the density with the round so sparse and dense graphs both occur.
                if (state >> 16) % 8 < 1 + (round / 3) % 6 {
                    g = g.with_edge(u, v);
                    adj[u] |= 1 << v;
                    adj[v] |= 1 << u;
                }
            }
        }
        assert_eq!(
            independent_domination_number(&g),
            brute(n, &adj),
            "round {round}"
        );
        checked += 1;
    }
    assert_eq!(checked, 600);
    Ok(())
}

#[test]
fn independent_domination_of_all_graphs_on_five_vertices() -> Result<(), Error> {
    let pairs: Vec<(usize, usize)> = (0..5)
        .flat_map(|u| ((u + 1)..5).map(move |v| (u, v)))
        .collect();
    for mask in 0_u32..(1 << pairs.len()) {
        let mut g = Graph::empty(5)?;
        let mut adj = vec![0_u32; 5];
        for (i, &(u, v)) in pairs.iter().enumerate() {
            if mask >> i & 1 == 1 {
                g = g.with_edge(u, v);
                adj[u] |= 1 << v;
                adj[v] |= 1 << u;
            }
        }
        assert_eq!(
            independent_domination_number(&g),
            brute(5, &adj),
            "mask {mask}"
        );
    }
    Ok(())
}
