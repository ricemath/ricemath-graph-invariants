//! Exact replay and independent identities for the additional family counts.
use ricemath_graph_invariants::Error;
use ricemath_graph_invariants::families::{
    labeled_forest_count, labeled_rooted_tree_count, labeled_tree_count,
    unlabeled_rooted_tree_count, unlabeled_tree_count,
};

type Count = fn(usize) -> Result<u128, Error>;

#[test]
fn replay_exact_rows() {
    let mut rows = [0; 3];
    for line in include_str!("data/families_more.tsv").lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 7);
        let (index, function): (usize, Count) = match fields[0] {
            "labeled_rooted_tree_count" => (0, labeled_rooted_tree_count),
            "labeled_forest_count" => (1, labeled_forest_count),
            "unlabeled_rooted_tree_count" => (2, unlabeled_rooted_tree_count),
            other => panic!("unknown function {other}"),
        };
        rows[index] += 1;
        assert_eq!(fields[2], "-");
        let result = function(fields[3].parse().unwrap());
        if fields[4] == "-" {
            assert_eq!(result, Ok(fields[5].parse().unwrap()), "{line}");
            if fields[6] != "-" {
                assert_eq!(result, Ok(fields[6].parse().unwrap()), "{line}");
            }
        } else {
            assert_eq!(fields[4], "InvalidInput:n");
            assert!(matches!(result, Err(Error::InvalidInput { name: "n", .. })));
            assert_eq!((fields[5], fields[6]), ("-", "-"));
        }
    }
    assert_eq!(rows, [29, 30, 86]);
}

#[test]
fn route_p_identities_and_boundaries() {
    for n in 1..=27 {
        assert_eq!(
            labeled_rooted_tree_count(n).unwrap(),
            u128::try_from(n).unwrap() * labeled_tree_count(n).unwrap()
        );
    }
    for (n, expected) in (1..).zip([1, 2, 7, 38, 291]) {
        assert_eq!(labeled_forest_count(n), Ok(expected));
    }
    for (n, expected) in (1..).zip([1, 1, 2, 4, 9, 20]) {
        assert_eq!(unlabeled_rooted_tree_count(n), Ok(expected));
    }
    for n in 1..=84 {
        assert!(unlabeled_tree_count(n).unwrap() <= unlabeled_rooted_tree_count(n).unwrap());
    }
    let boundaries: [(Count, u128, usize); 3] = [
        (labeled_rooted_tree_count, 0, 27),
        (labeled_forest_count, 1, 28),
        (unlabeled_rooted_tree_count, 0, 84),
    ];
    for (function, zero, max) in boundaries {
        assert_eq!(function(0), Ok(zero));
        assert!(function(max).is_ok());
        for n in [max + 1, usize::MAX] {
            assert!(matches!(
                function(n),
                Err(Error::InvalidInput { name: "n", .. })
            ));
        }
    }
}
