//! Exact replay and identities for edge colouring and colouring counts.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::chromatic::{
    acyclic_orientation_count, chromatic_index, line_graph, proper_colouring_count,
};
use ricemath_graph_invariants::{Error, Graph};

fn graph(text: &str) -> Graph {
    let (n, edges) = text.split_once(':').unwrap();
    let pairs: Vec<[usize; 2]> = edges
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (u, v) = s.split_once('-').unwrap();
            [u.parse().unwrap(), v.parse().unwrap()]
        })
        .collect();
    Graph::from_edges(n.parse().unwrap(), &pairs).unwrap()
}

#[test]
fn replay() {
    let mut rows = 0;
    for line in include_str!("data/chromatic_more.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let [function, case, encoded, ints, error, o, x]: [&str; 7] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let g = graph(encoded);
        let got = match function {
            "line_graph" => {
                line_graph(&g).map(|g| format!("{}:{:?}", g.order(), g.edges().collect::<Vec<_>>()))
            }
            "chromatic_index" => chromatic_index(&g).map(|v| v.to_string()),
            "acyclic_orientation_count" => acyclic_orientation_count(&g).map(|v| v.to_string()),
            "proper_colouring_count" => {
                proper_colouring_count(&g, ints.parse().unwrap()).map(|v| v.to_string())
            }
            _ => panic!("unknown function {function}"),
        };
        if error == "-" {
            let got = got.unwrap();
            for want in [o, x].into_iter().filter(|s| *s != "-") {
                let expected = if function == "line_graph" {
                    let g = graph(want);
                    format!("{}:{:?}", g.order(), g.edges().collect::<Vec<_>>())
                } else {
                    want.to_owned()
                };
                assert_eq!(got, expected, "{case} {function} {ints}");
            }
            if function == "chromatic_index" {
                let delta = (0..g.order()).map(|v| g.degree(v)).max().unwrap_or(0);
                let index: usize = got.parse().unwrap();
                assert!((delta..=delta + 1).contains(&index), "{case}");
                if ["p5", "k33", "star6", "q3", "grid3x3", "tree", "c4"].contains(&case) {
                    assert_eq!(index, delta, "{case}");
                }
            }
        } else {
            match error {
                "InvalidInput:g" => {
                    assert!(matches!(got, Err(Error::InvalidInput { name: "g", .. })));
                }
                "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. }))),
                _ => panic!("unknown error {error}"),
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 173);
}

#[test]
fn family_identities() {
    for n in 1..=6 {
        let g = Graph::complete(n).unwrap();
        let expected = if n == 1 {
            0
        } else if n % 2 == 0 {
            n - 1
        } else {
            n
        };
        assert_eq!(chromatic_index(&g), Ok(expected));
        assert_eq!(
            acyclic_orientation_count(&g),
            Ok((1..=u128::try_from(n).unwrap()).product())
        );
        for k in 0..u32::try_from(n).unwrap() {
            assert_eq!(proper_colouring_count(&g, k), Ok(0));
        }
    }
    assert_eq!(chromatic_index(&Graph::petersen()), Ok(4));
    for n in 3..=8 {
        let g = Graph::cycle(n).unwrap();
        let line = line_graph(&g).unwrap();
        assert_eq!(line.order(), n);
        assert!((0..n).all(|v| line.degree(v) == 2));
        assert_eq!(acyclic_orientation_count(&g), Ok((1 << n) - 2));
        assert_eq!(
            acyclic_orientation_count(&Graph::path(n).unwrap()),
            Ok(1 << (n - 1))
        );
    }
}

#[test]
fn capacity_and_zero_counts() {
    let g = Graph::cycle(32).unwrap();
    let line = line_graph(&g).unwrap();
    assert_eq!(line.order(), 32);
    for (i, e) in g.edges().enumerate() {
        for (j, f) in g.edges().enumerate() {
            assert_eq!(
                line.has_edge(i, j),
                i != j && e.iter().any(|v| f.contains(v))
            );
        }
    }
    assert_eq!(chromatic_index(&g), Ok(2));
    for g in [
        Graph::path(5).unwrap(),
        Graph::cycle(5).unwrap(),
        Graph::petersen(),
    ] {
        for k in 0..u32::try_from(ricemath_graph_invariants::chromatic_number(&g)).unwrap() {
            assert_eq!(proper_colouring_count(&g, k), Ok(0));
        }
    }
}

#[test]
fn empty_and_limits() {
    let g = Graph::empty(0).unwrap();
    assert_eq!(line_graph(&g), Ok(g));
    assert_eq!(chromatic_index(&g), Ok(0));
    assert_eq!(proper_colouring_count(&g, 0), Ok(1));
    assert_eq!(acyclic_orientation_count(&g), Ok(1));
    let g = Graph::complete(9).unwrap();
    assert!(matches!(
        line_graph(&g),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        chromatic_index(&g),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        proper_colouring_count(&Graph::empty(32).unwrap(), u32::MAX),
        Err(Error::NoValue { .. })
    ));
}
