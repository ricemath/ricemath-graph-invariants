//! Replay and independent property tests for the graph and tree counts.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::Error;
use ricemath_graph_invariants::families::{
    connected_labeled_graph_count, labeled_graph_count, labeled_tree_count,
    unlabeled_graph_count, unlabeled_tree_count,
};

type Count = fn(usize) -> Result<u128, Error>;

#[test]
fn replay_labeled_graph_count() {
    let r = common::replay_exact("labeled_graph_count", |_, i| {
        labeled_graph_count(i[0]).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (19, 2));
}

#[test]
fn replay_connected_labeled_graph_count() {
    let r = common::replay_exact("connected_labeled_graph_count", |_, i| {
        connected_labeled_graph_count(i[0]).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (19, 2));
}

#[test]
fn replay_labeled_tree_count() {
    let r = common::replay_exact("labeled_tree_count", |_, i| {
        labeled_tree_count(i[0]).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (31, 2));
}

#[test]
fn replay_unlabeled_graph_count() {
    let r = common::replay_exact("unlabeled_graph_count", |_, i| {
        unlabeled_graph_count(i[0]).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (19, 2));
}

#[test]
fn replay_unlabeled_tree_count() {
    let r = common::replay_exact("unlabeled_tree_count", |_, i| {
        unlabeled_tree_count(i[0]).map(common::one)
    });
    assert_eq!((r.rows, r.error_rows), (23, 2));
}

fn values(f: Count, n: usize) -> Vec<u128> {
    (0..=n).map(|k| f(k).unwrap()).collect()
}

#[test]
fn small_values() {
    assert_eq!(values(unlabeled_graph_count, 6), [1, 1, 2, 4, 11, 34, 156]);
    assert_eq!(values(unlabeled_tree_count, 7), [1, 1, 1, 1, 2, 3, 6, 11]);
    assert_eq!(
        values(connected_labeled_graph_count, 5),
        [1, 1, 1, 4, 38, 728]
    );
}

#[test]
fn connected_sum_identity() {
    for n in 1..=16usize {
        let mut sum = 0u128;
        for k in 1..=n {
            let mut b = 1u128;
            for i in 0..(k - 1) {
                b = b * u128::try_from(n - 1 - i).unwrap() / u128::try_from(i + 1).unwrap();
            }
            sum += b
                * connected_labeled_graph_count(k).unwrap()
                * labeled_graph_count(n - k).unwrap();
        }
        assert_eq!(sum, labeled_graph_count(n).unwrap(), "n = {n}");
    }
}

#[test]
fn labeled_bounds_unlabeled() {
    let mut fact = 1u128;
    for n in 1..=12usize {
        fact *= u128::try_from(n).unwrap();
        let l = labeled_graph_count(n).unwrap();
        let u = unlabeled_graph_count(n).unwrap();
        assert!(l >= u && l <= fact * u, "graphs n = {n}");
        let l = labeled_tree_count(n).unwrap();
        let u = unlabeled_tree_count(n).unwrap();
        assert!(l >= u && l <= fact * u, "trees n = {n}");
    }
}

#[test]
fn limits() {
    let cases: [(Count, usize); 5] = [
        (labeled_graph_count, 16),
        (connected_labeled_graph_count, 16),
        (labeled_tree_count, 28),
        (unlabeled_graph_count, 16),
        (unlabeled_tree_count, 84),
    ];
    for (f, max) in cases {
        assert!(f(max).is_ok());
        assert!(matches!(
            f(max + 1),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}
