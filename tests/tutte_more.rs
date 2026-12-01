//! Exact replay and independent family identities for flow and reliability polynomials.

use ricemath_graph_invariants::tutte::{flow_polynomial, reliability_polynomial};
use ricemath_graph_invariants::{Error, Graph, IntPoly};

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
    let mut errors = 0;
    for line in include_str!("data/tutte_more.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, encoded, _, error, o, x] = fields.as_slice() else {
            assert_eq!(fields.len(), 7);
            continue;
        };
        let g = graph(encoded);
        let got = match *function {
            "flow_polynomial" => flow_polynomial(&g),
            "reliability_polynomial" => reliability_polynomial(&g),
            _ => {
                assert_eq!(*function, "known function");
                continue;
            }
        };
        if *error == "-" {
            let got = got.unwrap();
            for want in [o, x].into_iter().filter(|s| **s != "-") {
                let coeffs: Vec<i128> = want.split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(got, IntPoly::from_coefficients(&coeffs).unwrap(), "{case}");
            }
        } else {
            errors += 1;
            match *error {
                "InvalidInput:g" => {
                    assert!(matches!(got, Err(Error::InvalidInput { name: "g", .. })))
                }
                "NoValue" => assert!(matches!(got, Err(Error::NoValue { .. }))),
                _ => assert_eq!(*error, "known error"),
            }
        }
        rows += 1;
    }
    assert_eq!((rows, errors), (34, 2));
}

#[test]
fn family_identities() {
    let k4 = flow_polynomial(&Graph::complete(4).unwrap()).unwrap();
    for x in -2_i128..=7 {
        assert_eq!(k4.evaluate(x), Ok((x - 1) * (x - 2) * (x - 3)));
    }
    for n in 3..=24 {
        let g = Graph::cycle(n).unwrap();
        assert_eq!(flow_polynomial(&g).unwrap().coefficients(), &[-1, 1]);
        let r = reliability_polynomial(&g).unwrap();
        assert_eq!(r.coefficient(n - 1), i128::try_from(n).unwrap());
        assert_eq!(r.coefficient(n), 1 - i128::try_from(n).unwrap());
        assert_eq!(
            (r.degree(), r.evaluate(0), r.evaluate(1)),
            (n, Ok(0), Ok(1))
        );
    }
    for n in 2..=25 {
        let g = Graph::path(n).unwrap();
        assert_eq!(flow_polynomial(&g).unwrap().coefficients(), &[0]);
        let r = reliability_polynomial(&g).unwrap();
        assert_eq!(
            (r.degree(), r.coefficient(n - 1), r.evaluate(1)),
            (n - 1, 1, Ok(1))
        );
        assert!(r.coefficients().iter().take(n - 1).all(|&v| v == 0));
    }
    for n in 0..=1 {
        let g = Graph::empty(n).unwrap();
        assert_eq!(flow_polynomial(&g).unwrap().coefficients(), &[1]);
        assert_eq!(reliability_polynomial(&g).unwrap().coefficients(), &[1]);
    }
    assert_eq!(
        reliability_polynomial(&Graph::empty(32).unwrap())
            .unwrap()
            .coefficients(),
        &[0]
    );
}
