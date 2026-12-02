//! Exact replay and route P identities for Seidel polynomials and walks.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::charpoly::{
    characteristic_polynomial as adjacency, closed_walk_count,
    seidel_characteristic_polynomial as seidel, walk_count,
};
use ricemath_graph_invariants::metric::triangle_count;
use ricemath_graph_invariants::{Error, Graph};
// Given independent rows, when each function runs, then O/X values or named errors agree.
#[test]
fn replay_exact_rows() {
    let text = include_str!("data/charpoly_seidel.tsv");
    let mut rows = 0;
    assert_eq!(walk_count(&Graph::path(2).unwrap(), 128).unwrap(), 2);
    assert_eq!(closed_walk_count(&Graph::path(2).unwrap(), 128).unwrap(), 2);
    for line in text.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, encoded, ints, error, oracle, external] = fields.as_slice() else {
            panic!("invalid row {line}");
        };
        let g = common::graph(encoded);
        let result = match *function {
            "seidel_characteristic_polynomial" => seidel(&g).map(|p| {
                let strings: Vec<_> = p.coefficients().iter().map(ToString::to_string).collect();
                strings.join(",")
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
    assert_eq!(rows, 103);
}
// Given graph families, when invariants run, then complement, empty and trace identities hold.
#[test]
fn route_p_identities() {
    for n in 0..=12 {
        let empty = Graph::empty(n).unwrap();
        assert_eq!(seidel(&empty), adjacency(&Graph::complete(n).unwrap()));
        for g in [empty, Graph::complete(n).unwrap(), Graph::path(n).unwrap()] {
            let p = seidel(&g).unwrap();
            let q = seidel(&g.complement()).unwrap();
            for j in 0..=n {
                let sign = if (n + j) % 2 == 0 { 1 } else { -1 };
                assert_eq!(q.coefficient(j), p.coefficient(j) * sign);
            }
            let triangles = u128::from(triangle_count(&g));
            let twice_edges = 2 * u128::try_from(g.size()).unwrap();
            assert_eq!(walk_count(&g, 1).unwrap(), twice_edges);
            assert_eq!(closed_walk_count(&g, 2).unwrap(), twice_edges);
            assert_eq!(closed_walk_count(&g, 3).unwrap(), 6 * triangles);
        }
    }
    for g in [
        Graph::empty(4).unwrap(),
        Graph::cycle(6).unwrap(),
        Graph::complete(5).unwrap(),
    ] {
        for k in [0, 1, 2, 3, 7] {
            let n = u128::try_from(g.order()).unwrap();
            let d = u128::try_from(g.degree(0)).unwrap();
            assert_eq!(walk_count(&g, k).unwrap(), n * d.pow(k));
        }
    }
}
