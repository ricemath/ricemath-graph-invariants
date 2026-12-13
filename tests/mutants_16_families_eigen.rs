//! Boundary tests for tree counts (mutation row 16).
use ricemath_graph_invariants::{labeled_tree_count, unlabeled_tree_count};

#[test]
fn tree_counts_at_small_boundaries() {
    assert_eq!(labeled_tree_count(1).unwrap(), 1);
    assert_eq!(labeled_tree_count(2).unwrap(), 1);
    assert_eq!(labeled_tree_count(3).unwrap(), 3);
    assert_eq!(unlabeled_tree_count(2).unwrap(), 1);
    assert_eq!(unlabeled_tree_count(3).unwrap(), 1);
    assert_eq!(unlabeled_tree_count(4).unwrap(), 2);
}
