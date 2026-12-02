//! Exact replay and identities for the matching number, maximum matching, Hosoya index, edge cover.

#[cfg(test)]
mod common;
use ricemath_graph_invariants::matching::{
    edge_cover_number, hosoya_index, matching_number, maximum_matching,
};
use ricemath_graph_invariants::{Error, Graph, perfect_matching_count};

fn graph(text: &str) -> Graph {
    let (n, edges) = text.split_once(':').unwrap();
    let pairs: Vec<_> = edges
        .split(',')
        .filter(|s| !s.is_empty() && *s != "-")
        .map(|s| {
            let (u, v) = s.split_once('-').unwrap();
            [u.parse().unwrap(), v.parse().unwrap()]
        })
        .collect();
    Graph::from_edges(n.parse().unwrap(), &pairs).unwrap()
}

fn check_matching(g: &Graph) {
    let mut out = [[0_usize; 2]; 16];
    let k = maximum_matching(g, &mut out).unwrap();
    assert_eq!(k, matching_number(g));
    let mut used = 0_u32;
    for &[u, v] in out.iter().take(k) {
        assert!(u < v && g.has_edge(u, v));
        assert_eq!(used & (1 << u | 1 << v), 0);
        used |= 1 << u | 1 << v;
    }
}

#[test]
fn replay() {
    let mut rows = 0;
    for line in include_str!("data/matching_more.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let [function, case, encoded, _ints, error, o, x]: [&str; 7] =
            line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let g = graph(encoded);
        let got: Result<u128, Error> = match function {
            "matching_number" => Ok(matching_number(&g) as u128),
            "maximum_matching" => {
                check_matching(&g);
                let mut out = [[0_usize; 2]; 16];
                maximum_matching(&g, &mut out).map(|k| k as u128)
            }
            "hosoya_index" => Ok(hosoya_index(&g)),
            "edge_cover_number" => edge_cover_number(&g).map(|k| k as u128),
            _ => panic!("unknown function {function}"),
        };
        match error {
            "-" => {
                for want in [o, x].into_iter().filter(|s| *s != "-") {
                    assert_eq!(got, Ok(want.parse().unwrap()), "{function} {case}");
                }
            }
            "NoValue" => assert!(
                matches!(got, Err(Error::NoValue { .. })),
                "{function} {case}"
            ),
            _ => panic!("unknown error {error}"),
        }
        rows += 1;
    }
    assert!(rows > 50);
}

#[test]
fn out_too_short() {
    let g = Graph::path(4).unwrap();
    let mut out = [[0_usize; 2]; 1];
    assert!(matches!(
        maximum_matching(&g, &mut out),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut none: [[usize; 2]; 0] = [];
    assert_eq!(
        maximum_matching(&Graph::empty(1).unwrap(), &mut none),
        Ok(0)
    );
}

#[test]
fn identities() {
    for n in 1..=16 {
        let p = Graph::path(n).unwrap();
        let k = Graph::complete(n).unwrap();
        for g in [&p, &k, &Graph::star(n).unwrap()] {
            check_matching(g);
            let perfect = perfect_matching_count(g) > 0;
            assert_eq!(matching_number(g) == n / 2 && n % 2 == 0, perfect);
        }
        assert_eq!(matching_number(&p), n / 2);
        assert_eq!(
            edge_cover_number(&p).ok().map(|c| c + matching_number(&p)),
            (n > 1).then_some(n)
        );
        let (mut a, mut b) = (1_u128, 1_u128);
        for _ in 0..n {
            (a, b) = (b, a + b);
        }
        assert_eq!(hosoya_index(&p), b, "fibonacci n={n}");
    }
    // involution counts: I(n) = I(n-1) + (n-1) I(n-2)
    let (mut a, mut b) = (1_u128, 1_u128);
    for n in 2..=12_usize {
        (a, b) = (b, b + (n as u128 - 1) * a);
        assert_eq!(hosoya_index(&Graph::complete(n).unwrap()), b, "K{n}");
    }
    assert_eq!(hosoya_index(&Graph::empty(0).unwrap()), 1);
}
