//! Exact Euler-transform counts and independent family bounds.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::Error;
use ricemath_graph_invariants::families::{
    labeled_bicoloured_graph_count, labeled_even_graph_count, labeled_graph_count,
    unlabeled_connected_graph_count, unlabeled_forest_count, unlabeled_graph_count,
    unlabeled_tree_count,
};
type Count = fn(usize) -> Result<u128, Error>;
#[test]
fn replay_exact_rows() {
    for line in include_str!("data/families_euler.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let function: Count = match fields[0] {
            "unlabeled_connected_graph_count" => unlabeled_connected_graph_count,
            "unlabeled_forest_count" => unlabeled_forest_count,
            "labeled_even_graph_count" => labeled_even_graph_count,
            "labeled_bicoloured_graph_count" => labeled_bicoloured_graph_count,
            other => panic!("unknown function {other}"),
        };
        let result = function(fields[3].parse().unwrap());
        if fields[4] == "-" {
            assert_eq!(result, Ok(fields[5].parse().unwrap()), "{line}");
            if fields[6] != "-" {
                assert_eq!(result, Ok(fields[6].parse().unwrap()), "{line}");
            }
        } else {
            assert_eq!(fields[4], "InvalidInput:n");
            assert!(matches!(result, Err(Error::InvalidInput { name: "n", .. })));
        }
    }
}
#[test]
fn route_p_bounds() {
    for n in 0..=16 {
        assert!(unlabeled_connected_graph_count(n).unwrap() <= unlabeled_graph_count(n).unwrap());
    }
    for n in 0..=84 {
        assert!(unlabeled_forest_count(n).unwrap() >= unlabeled_tree_count(n).unwrap());
    }
    for n in 1..=17 {
        assert_eq!(labeled_even_graph_count(n), labeled_graph_count(n - 1));
    }
    for n in 0..=20 {
        assert!(labeled_bicoloured_graph_count(n).unwrap() >= 2u128.pow(u32::try_from(n).unwrap()));
    }
    for function in [
        unlabeled_connected_graph_count,
        unlabeled_forest_count,
        labeled_even_graph_count,
        labeled_bicoloured_graph_count,
    ] {
        assert_eq!(function(0), Ok(1));
        assert!(matches!(
            function(usize::MAX),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}
