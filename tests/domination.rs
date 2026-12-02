//! Exact domination replay and independent family identities.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::independence::{
    MAX_DOMINATION_VERTICES, domination_number, domination_polynomial, independence_number,
    independent_domination_number, vertex_cover_number,
};
use ricemath_graph_invariants::{Error, Graph};

#[test]
fn replay() {
    let mut rows = 0;
    for line in include_str!("data/domination.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
    {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, case, encoded, _, error, o, x] = fields.as_slice() else {
            panic!("bad row")
        };
        let (n, edges) = encoded.split_once(':').unwrap();
        let edges: Vec<_> = edges
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|e| {
                let (u, v) = e.split_once('-').unwrap();
                [u.parse().unwrap(), v.parse().unwrap()]
            })
            .collect();
        let g = Graph::from_edges(n.parse().unwrap(), &edges).unwrap();
        let got = match *function {
            "domination_polynomial" => domination_polynomial(&g).map(|p| p.coefficients().to_vec()),
            "domination_number" => domination_number(&g).map(|v| vec![i128::try_from(v).unwrap()]),
            "independent_domination_number" => Ok(vec![
                i128::try_from(independent_domination_number(&g)).unwrap(),
            ]),
            "vertex_cover_number" => Ok(vec![i128::try_from(vertex_cover_number(&g)).unwrap()]),
            _ => panic!("unknown function"),
        };
        if *error == "-" {
            let got = got.unwrap();
            for want in [o, x].into_iter().filter(|s| **s != "-") {
                let want: Vec<i128> = want.split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(got, want, "{function} {case}");
            }
        } else {
            assert_eq!(*error, "InvalidInput:g");
            assert!(matches!(got, Err(Error::InvalidInput { name: "g", .. })));
        }
        rows += 1;
    }
    assert_eq!(rows, 114);
}

#[test]
fn family_identities() {
    for n in 0..=10 {
        let complete = domination_polynomial(&Graph::complete(n).unwrap()).unwrap();
        for x in 1_i128..=3 {
            assert_eq!(
                complete.evaluate(x),
                Ok((1 + x).pow(u32::try_from(n).unwrap()) - i128::from(n != 0))
            );
        }
        let empty = Graph::empty(n).unwrap();
        let p = domination_polynomial(&empty).unwrap();
        assert_eq!(p.degree(), n);
        assert_eq!(p.coefficient(n), 1);
        assert_eq!(p.evaluate(1), Ok(1));
        assert_eq!(independent_domination_number(&empty), n);
        for g in [Graph::path(n).unwrap(), Graph::complete(n).unwrap(), empty] {
            let gamma = domination_number(&g).unwrap();
            let i = independent_domination_number(&g);
            let alpha = independence_number(&g);
            assert!(gamma <= i && i <= alpha);
            assert_eq!(vertex_cover_number(&g) + alpha, n);
            assert_eq!(
                domination_polynomial(&g).unwrap().evaluate(1).unwrap() % 2,
                1
            );
        }
        assert_eq!(
            domination_number(&Graph::path(n).unwrap()),
            Ok(n.div_ceil(3))
        );
        if n >= 3 {
            assert_eq!(
                domination_number(&Graph::cycle(n).unwrap()),
                Ok(n.div_ceil(3))
            );
        }
    }
    assert_eq!(
        domination_number(&Graph::complete(MAX_DOMINATION_VERTICES).unwrap()),
        Ok(1)
    );
    for g in [Graph::empty(32).unwrap(), Graph::complete(32).unwrap()] {
        assert!(matches!(
            domination_polynomial(&g),
            Err(Error::InvalidInput { name: "g", .. })
        ));
        assert_eq!(independent_domination_number(&g), independence_number(&g));
    }
}
