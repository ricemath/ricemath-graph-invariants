//! Exact replay and route P identities for signless and distance polynomials.

use ricemath_graph_invariants::charpoly::{
    characteristic_polynomial, distance_characteristic_polynomial,
    laplacian_characteristic_polynomial, signless_laplacian_characteristic_polynomial,
};
use ricemath_graph_invariants::{Error, Graph};

fn graph(text: &str) -> Graph {
    let (n, pairs) = text.split_once(':').unwrap();
    let edges: Vec<[usize; 2]> = pairs
        .split(',')
        .filter(|s| *s != "-")
        .map(|s| {
            let (u, v) = s.split_once('-').unwrap();
            [u.parse().unwrap(), v.parse().unwrap()]
        })
        .collect();
    Graph::from_edges(n.parse().unwrap(), &edges).unwrap()
}

// Given generated exact rows, when both functions run, then O and X or the named error agree.
#[test]
fn replay_exact_rows() {
    let mut rows = 0;
    let mut errors = 0;
    for line in include_str!("data/charpoly_more.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, encoded, ints, error, oracle, external] = fields.as_slice() else {
            panic!("invalid row: {line}");
        };
        assert_eq!(*ints, "-");
        let g = graph(encoded);
        let result = match *function {
            "signless_laplacian_characteristic_polynomial" => {
                signless_laplacian_characteristic_polynomial(&g)
            }
            "distance_characteristic_polynomial" => distance_characteristic_polynomial(&g),
            _ => panic!("unknown function {function}"),
        };
        if *error == "NoValue" {
            assert!(
                matches!(result, Err(Error::NoValue { .. })),
                "{function} {case}"
            );
            assert_eq!((*oracle, *external), ("-", "-"));
            errors += 1;
        } else {
            assert_eq!(*error, "-");
            let p = result.unwrap();
            assert_eq!(p.degree(), g.order(), "{case}");
            for values in [oracle, external].into_iter().filter(|s| **s != "-") {
                let expected: Vec<i128> = values.split(',').map(|s| s.parse().unwrap()).collect();
                assert_eq!(p.coefficients(), expected, "{function} {case}");
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 34);
    assert!(errors >= 2);
}

// Given bipartite graphs, when Q and L are evaluated, then their polynomials agree.
#[test]
fn bipartite_and_trace_identities() {
    for g in [
        Graph::path(5).unwrap(),
        Graph::cycle(6).unwrap(),
        Graph::complete_bipartite(3, 4).unwrap(),
        Graph::hypercube(4).unwrap(),
        Graph::empty(4).unwrap(),
    ] {
        let q = signless_laplacian_characteristic_polynomial(&g).unwrap();
        assert_eq!(q, laplacian_characteristic_polynomial(&g).unwrap());
        assert_eq!(
            q.coefficient(g.order() - 1),
            -2 * i128::try_from(g.size()).unwrap()
        );
    }
    for g in [
        Graph::complete(5).unwrap(),
        Graph::petersen(),
        Graph::wheel(7).unwrap(),
    ] {
        let q = signless_laplacian_characteristic_polynomial(&g).unwrap();
        assert_eq!(
            q.coefficient(g.order() - 1),
            -2 * i128::try_from(g.size()).unwrap()
        );
        assert_eq!(
            distance_characteristic_polynomial(&g)
                .unwrap()
                .coefficient(g.order() - 1),
            0
        );
    }
}

// Given complete graphs (including no vertices), when distance is evaluated, then D equals A.
#[test]
fn complete_distance_equals_adjacency() {
    for n in 0..=12 {
        let g = Graph::complete(n).unwrap();
        assert_eq!(
            distance_characteristic_polynomial(&g).unwrap(),
            characteristic_polynomial(&g).unwrap()
        );
    }
}
