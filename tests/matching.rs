//! Replay and independent property tests for matching invariants.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::Graph;
use ricemath_graph_invariants::matching::{matching_polynomial, perfect_matching_count};

#[test]
fn replay_polynomial() {
    let r = common::replay_exact("matching_polynomial", |g, _| {
        Ok(common::poly(&matching_polynomial(g)))
    });
    assert_eq!((r.rows, r.error_rows), (35, 0));
}

#[test]
fn replay_perfect_count() {
    let r = common::replay_exact("perfect_matching_count", |g, _| {
        Ok(common::one(perfect_matching_count(g)))
    });
    assert_eq!((r.rows, r.error_rows), (35, 0));
}

#[test]
fn path_characteristic_recurrence() {
    let mut previous = vec![0];
    let mut current = vec![1];
    for n in 0..=7 {
        assert_eq!(
            matching_polynomial(&Graph::path(n).unwrap()).coefficients(),
            current
        );
        let mut next = vec![0; current.len() + 1];
        for (target, &value) in next.iter_mut().skip(1).zip(&current) {
            *target = value;
        }
        for (target, &value) in next.iter_mut().zip(&previous) {
            *target -= value;
        }
        previous = current;
        current = next;
    }
}

// Fraction-free elimination provides an independent determinant, including zero pivots.
fn characteristic_value(g: &Graph, x: i128) -> i128 {
    let n = g.order();
    let mut matrix: Vec<Vec<i128>> = (0..n)
        .map(|u| {
            (0..n)
                .map(|v| {
                    if u == v {
                        x
                    } else {
                        -i128::from(g.has_edge(u, v))
                    }
                })
                .collect()
        })
        .collect();
    let mut previous = 1;
    let mut sign = 1;
    for k in 0..n.saturating_sub(1) {
        let Some(pivot_row) = (k..n).find(|&i| *matrix.get(i).unwrap().get(k).unwrap() != 0) else {
            return 0;
        };
        if pivot_row != k {
            matrix.swap(k, pivot_row);
            sign = -sign;
        }
        let pivot = *matrix.get(k).unwrap().get(k).unwrap();
        for i in k + 1..n {
            let below = *matrix.get(i).unwrap().get(k).unwrap();
            for j in k + 1..n {
                let numerator = pivot * matrix.get(i).unwrap().get(j).unwrap()
                    - below * matrix.get(k).unwrap().get(j).unwrap();
                assert_eq!(numerator % previous, 0);
                *matrix.get_mut(i).unwrap().get_mut(j).unwrap() = numerator / previous;
            }
            *matrix.get_mut(i).unwrap().get_mut(k).unwrap() = 0;
        }
        previous = pivot;
    }
    sign * matrix.last().unwrap().last().unwrap()
}

#[test]
fn forest_characteristic_determinants() {
    let tree = Graph::from_edges(7, &[[0, 1], [0, 2], [1, 3], [1, 4], [2, 5], [5, 6]]).unwrap();
    let forest = Graph::from_edges(7, &[[0, 1], [1, 2], [3, 4]]).unwrap();
    for g in [
        Graph::path(7).unwrap(),
        Graph::star(6).unwrap(),
        tree,
        forest,
    ] {
        let p = matching_polynomial(&g);
        for x in 0..=4 {
            assert_eq!(
                p.evaluate(x),
                Ok(characteristic_value(&g, x)),
                "{g:?}, x={x}"
            );
        }
    }
}

#[test]
fn complete_perfect_matchings() {
    let mut want = 1_u128;
    for k in 1..=5 {
        want *= u128::try_from(2 * k - 1).unwrap();
        let g = Graph::complete(2 * k).unwrap();
        assert_eq!(perfect_matching_count(&g), want);
    }
}

#[test]
fn edge_coefficient_and_parity() {
    for g in [
        Graph::complete(8).unwrap(),
        Graph::cycle(7).unwrap(),
        Graph::petersen(),
        Graph::from_edges(6, &[[1, 4], [2, 5]]).unwrap(),
    ] {
        let p = matching_polynomial(&g);
        assert_eq!(p.degree(), g.order());
        assert_eq!(p.coefficient(g.order()), 1);
        assert_eq!(
            p.coefficient(g.order() - 2),
            -i128::try_from(g.size()).unwrap()
        );
        for (power, &coefficient) in p.coefficients().iter().enumerate() {
            if power % 2 != g.order() % 2 {
                assert_eq!(coefficient, 0);
            }
        }
    }
}

#[test]
fn perfect_matching_edge_cases() {
    assert_eq!(perfect_matching_count(&Graph::petersen()), 6);
    assert_eq!(perfect_matching_count(&Graph::empty(0).unwrap()), 1);
    for n in (1..=31).step_by(2) {
        assert_eq!(perfect_matching_count(&Graph::complete(n).unwrap()), 0);
    }
    for n in [1, 2, 31, 32] {
        assert_eq!(perfect_matching_count(&Graph::empty(n).unwrap()), 0);
        let p = matching_polynomial(&Graph::empty(n).unwrap());
        assert_eq!(p.degree(), n);
        assert_eq!(p.coefficient(n), 1);
        assert!(p.coefficients().iter().take(n).all(|&c| c == 0));
    }
    let edges: Vec<[usize; 2]> = (0..32).step_by(2).map(|v| [v, v + 1]).collect();
    assert_eq!(
        perfect_matching_count(&Graph::from_edges(32, &edges).unwrap()),
        1
    );
    assert_eq!(perfect_matching_count(&Graph::star(6).unwrap()), 0);
}
