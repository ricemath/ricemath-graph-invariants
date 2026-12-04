//! Small exact graph cases guarding search and arithmetic boundaries.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::chromatic::line_graph;
use ricemath_graph_invariants::independence::{
    domination_polynomial, independent_domination_number,
};
use ricemath_graph_invariants::matching::{matching_number, maximum_matching};
use ricemath_graph_invariants::{Graph, spanning_tree_count};

#[test]
fn all_five_vertex_independent_dominating_sets() {
    // Enumerate subsets directly from the definition, independently of vertex recursion.
    let edges: Vec<_> = (0..5)
        .flat_map(|u| (u + 1..5).map(move |v| [u, v]))
        .collect();
    for mask in 0_u32..1 << edges.len() {
        let selected: Vec<_> = edges
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, &e)| e)
            .collect();
        let g = Graph::from_edges(5, &selected).unwrap();
        let expected = (0_u32..32)
            .filter(|&set| {
                !selected
                    .iter()
                    .any(|&[u, v]| set & (1 << u) != 0 && set & (1 << v) != 0)
                    && (0..5).all(|v| {
                        set & (1 << v) != 0
                            || selected.iter().any(|&[a, b]| {
                                (a == v && set & (1 << b) != 0) || (b == v && set & (1 << a) != 0)
                            })
                    })
            })
            .map(|s| s.count_ones() as usize)
            .min()
            .unwrap();
        assert_eq!(
            independent_domination_number(&g),
            expected,
            "edges {selected:?}"
        );
    }
}

#[test]
fn matching_can_leave_the_lowest_vertex_unmatched() {
    // The lowest vertex is isolated; the other four have two disjoint edges.
    let g = Graph::from_edges(5, &[[1, 2], [3, 4]]).unwrap();
    assert_eq!(matching_number(&g), 2);
    let mut out = [[usize::MAX; 2]; 2];
    assert_eq!(maximum_matching(&g, &mut out), Ok(2));
    assert!(out.iter().all(|&[u, v]| g.has_edge(u, v)));
    let vertices: Vec<_> = out.into_iter().flatten().collect();
    for (i, v) in vertices.iter().enumerate() {
        assert!(!vertices.iter().skip(i + 1).any(|w| w == v));
    }
}

#[test]
fn line_graph_edge_limit_is_inclusive() {
    let g = Graph::cycle(32).unwrap();
    let line = line_graph(&g).unwrap();
    assert_eq!(line.order(), 32);
    assert_eq!(line.size(), 32);
    assert!((0..32).all(|v| line.degree(v) == 2));
}

#[test]
fn dominating_sets_of_a_single_edge_and_an_isolate() {
    // The isolate is mandatory; the edge contributes either endpoint or both.
    let g = Graph::from_edges(3, &[[0, 1]]).unwrap();
    assert_eq!(
        domination_polynomial(&g).unwrap().coefficients(),
        &[0, 0, 2, 1]
    );
}

#[test]
fn tree_counts_cross_both_crt_boundaries() {
    // The complete-graph tree count for K_n, independently specified in PLAN.md C7.
    for n in [18_usize, 27, 28] {
        let exponent = u32::try_from(n - 2).unwrap();
        assert_eq!(
            spanning_tree_count(&Graph::complete(n).unwrap()),
            Ok((n as u128).pow(exponent))
        );
    }
}

#[test]
fn all_four_vertex_dominating_subsets() {
    let edges = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
    for mask in 0_u32..64 {
        let selected: Vec<_> = edges
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, &e)| e)
            .collect();
        let g = Graph::from_edges(4, &selected).unwrap();
        let p = domination_polynomial(&g).unwrap();
        let mut counts = [0_i128; 5];
        for set in 0_u32..16 {
            if (0..4).all(|v| {
                set & (1 << v) != 0
                    || selected.iter().any(|&[a, b]| {
                        (a == v && set & (1 << b) != 0) || (b == v && set & (1 << a) != 0)
                    })
            }) {
                *counts.get_mut(set.count_ones() as usize).unwrap() += 1;
            }
        }
        assert_eq!(p.coefficients(), counts, "edges {selected:?}");
    }
}
