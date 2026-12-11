//! Boundary tests for the tree counts in the families module.
use ricemath_graph_invariants::{labeled_tree_count, unlabeled_tree_count};

#[test]
fn tree_counts_at_small_boundaries() {
    // Cayley: n^(n-2); unlabeled trees: 1,1,1,1,2,3 (OEIS A000055, small exact values).
    assert_eq!(labeled_tree_count(0).unwrap(), 1);
    assert_eq!(labeled_tree_count(1).unwrap(), 1);
    assert_eq!(labeled_tree_count(2).unwrap(), 1);
    assert_eq!(labeled_tree_count(3).unwrap(), 3);
    assert_eq!(unlabeled_tree_count(2).unwrap(), 1);
    assert_eq!(unlabeled_tree_count(3).unwrap(), 1);
    assert_eq!(unlabeled_tree_count(4).unwrap(), 2);
    assert_eq!(unlabeled_tree_count(5).unwrap(), 3);
}
