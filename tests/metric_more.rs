//! Exact replay and family identities for eccentricity and degree distances.

#[cfg(test)]
mod common;
use ricemath_graph_invariants::metric::{
    center, degree_distance, eccentricity, gutman_index, hyper_wiener_index, is_bipartite,
    odd_girth, periphery,
};
use ricemath_graph_invariants::{Error, Graph};

fn graph(text: &str) -> Graph {
    let (n, edges) = text.split_once(':').unwrap();
    let pairs: Vec<_> = edges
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
    for line in include_str!("data/metric_more.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let [function, case, encoded, ints, error, o, x]: [&str; 7] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let g = graph(encoded);
        let got = match function {
            "eccentricity" => {
                eccentricity(&g, ints.parse().unwrap()).map(|v| u64::try_from(v).unwrap())
            }
            "center" => center(&g).map(u64::from),
            "periphery" => periphery(&g).map(u64::from),
            "is_bipartite" => Ok(u64::from(is_bipartite(&g))),
            "odd_girth" => odd_girth(&g).map(|v| u64::try_from(v).unwrap()),
            "hyper_wiener_index" => hyper_wiener_index(&g),
            "degree_distance" => degree_distance(&g),
            "gutman_index" => gutman_index(&g),
            _ => panic!("unknown function {function}"),
        };
        match error {
            "-" => {
                for want in [o, x].into_iter().filter(|s| *s != "-") {
                    assert_eq!(got, Ok(want.parse().unwrap()), "{function} {case} {ints}");
                }
            }
            "NoValue" => assert!(
                matches!(got, Err(Error::NoValue { .. })),
                "{function} {case}"
            ),
            "InvalidInput:v" => assert!(matches!(got, Err(Error::InvalidInput { name: "v", .. }))),
            _ => panic!("unknown error {error}"),
        }
        rows += 1;
    }
    assert!(rows > 300);
}

#[test]
fn family_identities() {
    for n in 1..=32 {
        let p = Graph::path(n).unwrap();
        let middle = (1_u32 << (n / 2)) | (1_u32 << ((n - 1) / 2));
        assert_eq!(center(&p), Ok(middle));
        assert_eq!(periphery(&p), Ok(1 | (1_u32 << (n - 1))));
        assert!(is_bipartite(&p));
        assert!(matches!(odd_girth(&p), Err(Error::NoValue { .. })));
        for v in 0..n {
            assert_eq!(eccentricity(&p, v), Ok(v.max(n - 1 - v)));
        }
        let n = u64::try_from(n).unwrap();
        assert_eq!(
            gutman_index(&Graph::complete(usize::try_from(n).unwrap()).unwrap()),
            Ok((n - 1).pow(2) * n * (n - 1) / 2)
        );
    }
    for n in (3..=31).step_by(2) {
        assert_eq!(odd_girth(&Graph::cycle(n).unwrap()), Ok(n));
    }
    let p = Graph::petersen();
    assert_eq!(center(&p), Ok(p.vertex_set()));
    assert_eq!(periphery(&p), Ok(p.vertex_set()));
}
