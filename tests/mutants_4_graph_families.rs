//! Boundary and graph-invariant checks for the reported equivalent mutants.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::{Graph, labeled_tree_count, unlabeled_tree_count};

#[test]
fn tree_count_shortcut_boundaries() {
    // There is one tree on two labels, and one tree shape on three vertices.
    for n in 0..=2 {
        assert_eq!(labeled_tree_count(n), Ok(1));
    }
    for n in 0..=3 {
        assert_eq!(unlabeled_tree_count(n), Ok(1));
    }
}

#[test]
fn deletion_preserves_edges_on_both_sides_of_removed_label() {
    let graph = Graph::from_edges(32, &[[0, 1], [0, 16], [0, 31], [16, 31]]).unwrap();
    let expected = Graph::from_edges(31, &[[0, 1], [0, 15], [0, 30], [15, 30]]).unwrap();
    assert_eq!(graph.without_vertex(8), expected);
    let expected = Graph::from_edges(31, &[[0, 15], [0, 30], [15, 30]]).unwrap();
    assert_eq!(graph.without_vertex(0), expected);
    let expected = Graph::from_edges(31, &[[0, 1], [0, 16]]).unwrap();
    assert_eq!(graph.without_vertex(31), expected);
}

#[test]
fn contraction_keeps_common_and_exclusive_neighbors() {
    // Vertex 3 is common, 0 belongs only to 1, and 5 belongs only to 4.
    let graph = Graph::from_edges(6, &[[0, 1], [1, 3], [3, 4], [4, 5], [1, 4]]).unwrap();
    let expected = Graph::from_edges(5, &[[0, 1], [1, 3], [1, 4]]).unwrap();
    assert_eq!(graph.contract(1, 4), expected);
    assert_eq!(graph.contract(4, 1), expected);
}

#[test]
fn edge_iteration_skips_lower_neighbors_and_stays_exhausted() {
    let graph = Graph::from_edges(32, &[[0, 1], [1, 3], [3, 31], [1, 31]]).unwrap();
    let mut edges = graph.edges();
    // Fixed calls also detect repeated items without collecting an unbounded iterator.
    for edge in [[0, 1], [1, 3], [1, 31], [3, 31]] {
        assert_eq!(edges.next(), Some(edge));
    }
    assert_eq!(edges.next(), None);
    assert_eq!(edges.next(), None);
}
