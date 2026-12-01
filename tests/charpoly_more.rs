//! Exact replay and route P identities for signless and distance polynomials.

use ricemath_graph_invariants::charpoly::{
    characteristic_polynomial as adjacency, distance_characteristic_polynomial as distance,
    laplacian_characteristic_polynomial as laplacian,
    signless_laplacian_characteristic_polynomial as signless,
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

// Given exact rows, when both functions run, then O, X, trace identities or named errors agree.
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
            "signless_laplacian_characteristic_polynomial" => signless(&g),
            "distance_characteristic_polynomial" => distance(&g),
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
            if function.starts_with("signless")
                && matches!(
                    *case,
                    "P5" | "C6" | "K3_4" | "star7" | "Q4" | "grid3_4" | "Q5" | "C32"
                )
            {
                assert_eq!(p, laplacian(&g).unwrap(), "bipartite {case}");
            }
            if g.order() > 0 {
                let trace = if function.starts_with("signless") {
                    -2 * i128::try_from(g.size()).unwrap()
                } else {
                    0
                };
                assert_eq!(p.coefficient(g.order() - 1), trace, "{function} {case}");
            }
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

// Given complete graphs (including no vertices), when distance is evaluated, then D equals A.
#[test]
fn complete_distance_equals_adjacency() {
    for n in 0..=12 {
        let g = Graph::complete(n).unwrap();
        assert_eq!(distance(&g).unwrap(), adjacency(&g).unwrap());
    }
}
