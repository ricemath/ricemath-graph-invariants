//! Exact replay and route P identities for Seidel polynomials and walks.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::charpoly::{
    characteristic_polynomial, closed_walk_count, seidel_characteristic_polynomial as seidel,
    walk_count,
};
use ricemath_graph_invariants::{Error, Graph};

// Given independent rows, when each function runs, then O/X values or named errors agree.
#[test]
fn replay_exact_rows() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/charpoly_seidel.tsv"
    ))
    .unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, encoded, ints, error, oracle, external] = fields.as_slice() else {
            panic!("invalid row {line}");
        };
        let g = common::graph(encoded);
        let result = match *function {
            "seidel_characteristic_polynomial" => seidel(&g).map(|p| {
                p.coefficients()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            }),
            "walk_count" => walk_count(&g, ints.parse().unwrap()).map(|v| v.to_string()),
            "closed_walk_count" => {
                closed_walk_count(&g, ints.parse().unwrap()).map(|v| v.to_string())
            }
            _ => panic!("unknown function {function}"),
        };
        match *error {
            "NoValue" => assert!(matches!(result, Err(Error::NoValue { .. })), "{case}"),
            "InvalidInput:k" => assert!(
                matches!(result, Err(Error::InvalidInput { name: "k", .. })),
                "{case}"
            ),
            "-" => {
                let got = result.unwrap();
                assert_eq!(got, *oracle, "{function} {case} k={ints}");
                if *external != "-" {
                    assert_eq!(got, *external, "{function} {case}");
                }
            }
            _ => panic!("unknown error {error}"),
        }
        rows += 1;
    }
    assert_eq!(rows, 105);
}

// Given graph families, when invariants run, then complement, empty and trace identities hold.
#[test]
fn route_p_identities() {
    for n in 0..=12 {
        let empty = Graph::empty(n).unwrap();
        assert_eq!(
            seidel(&empty).unwrap(),
            characteristic_polynomial(&Graph::complete(n).unwrap()).unwrap()
        );
        for g in [empty, Graph::complete(n).unwrap(), Graph::path(n).unwrap()] {
            let p = seidel(&g).unwrap();
            let q = seidel(&g.complement()).unwrap();
            for j in 0..=n {
                assert_eq!(
                    q.coefficient(j),
                    p.coefficient(j) * if (n + j) % 2 == 0 { 1 } else { -1 }
                );
            }
            let twice_edges = 2 * u128::try_from(g.size()).unwrap();
            assert_eq!(walk_count(&g, 1).unwrap(), twice_edges);
            assert_eq!(closed_walk_count(&g, 2).unwrap(), twice_edges);
            assert_eq!(
                closed_walk_count(&g, 3).unwrap(),
                6 * u128::from(ricemath_graph_invariants::metric::triangle_count(&g))
            );
            if n > 0 {
                for k in [0, 1, 2, 3, 7, 128] {
                    let regular = Graph::empty(n).unwrap();
                    assert_eq!(
                        walk_count(&regular, k).unwrap(),
                        u128::try_from(n).unwrap() * 0_u128.pow(k)
                    );
                }
            }
        }
    }
    for g in [Graph::cycle(6).unwrap(), Graph::complete(5).unwrap()] {
        for k in [0, 1, 2, 3, 7] {
            assert_eq!(
                walk_count(&g, k).unwrap(),
                u128::try_from(g.order()).unwrap() * u128::try_from(g.degree(0)).unwrap().pow(k)
            );
        }
    }
    assert_eq!(rows, 107);
}

// Given any graph, when complemented, then S changes sign and the polynomial follows.
#[test]
fn seidel_properties() {
    for n in 0..=12 {
        let empty = Graph::empty(n).unwrap();
        assert_eq!(
            seidel(&empty).unwrap(),
            characteristic_polynomial(&Graph::complete(n).unwrap()).unwrap()
        );
        for g in [empty, Graph::path(n).unwrap(), Graph::complete(n).unwrap()] {
            let p = seidel(&g).unwrap();
            let q = seidel(&g.complement()).unwrap();
            for i in 0..=n {
                assert_eq!(
                    q.coefficient(i),
                    if (n + i) % 2 == 0 {
                        p.coefficient(i)
                    } else {
                        -p.coefficient(i)
                    }
                );
            }
            let twice_edges = 2 * u128::try_from(g.size()).unwrap();
            assert_eq!(walk_count(&g, 1).unwrap(), twice_edges);
            assert_eq!(closed_walk_count(&g, 2).unwrap(), twice_edges);
            assert_eq!(
                closed_walk_count(&g, 3).unwrap(),
                6 * u128::from(ricemath_graph_invariants::metric::triangle_count(&g))
            );
        }
    }
}
