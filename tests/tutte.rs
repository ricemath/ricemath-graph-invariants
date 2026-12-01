//! Tests of the Tutte polynomial: replay of every exact fixture row, and the route P identities.

#[cfg(test)]
mod common;

use ricemath_graph_invariants::trees::spanning_tree_count;
use ricemath_graph_invariants::tutte::tutte_polynomial;
use ricemath_graph_invariants::{Error, Graph, TuttePoly};

#[test]
fn replay() {
    let r = common::replay_exact("tutte_polynomial", |g, _| {
        tutte_polynomial(g).map(|t| common::tutte(&t))
    });
    assert_eq!((r.rows, r.error_rows), (35, 2));
}

/// Route P: the triangle is `x^2 + x + y`, and `C_n` is `x^{n-1} + ... + x + y`.
#[test]
fn cycles() {
    let triangle = tutte_polynomial(&Graph::cycle(3).unwrap()).unwrap();
    let want = TuttePoly::from_coefficients(2, 1, &[0, 1, 1, 0, 1, 0]).unwrap();
    assert_eq!(triangle, want);
    for n in 3..=24 {
        let t = tutte_polynomial(&Graph::cycle(n).unwrap()).unwrap();
        assert_eq!((t.x_degree(), t.y_degree()), (n - 1, 1), "C_{n}");
        for i in 0..n {
            for j in 0..=1 {
                let on = (j == 1 && i == 0) || (j == 0 && i > 0);
                assert_eq!(t.coefficient(i, j), u64::from(on), "C_{n} {i} {j}");
            }
        }
    }
}

/// Route P: `T(1, 1)` equals the spanning tree count on five connected graphs.
#[test]
fn value_at_one_one() {
    let graphs = [
        Graph::path(7).unwrap(),
        Graph::cycle(8).unwrap(),
        Graph::complete(6).unwrap(),
        Graph::complete_bipartite(3, 4).unwrap(),
        Graph::petersen(),
    ];
    for g in graphs {
        let t = tutte_polynomial(&g).unwrap();
        let trees = i128::try_from(spanning_tree_count(&g).unwrap()).unwrap();
        assert_eq!(t.evaluate(1, 1), Ok(trees));
    }
}

/// Route P: `T(2, 2) = 2^m` for a graph of `m` edges.
#[test]
fn value_at_two_two() {
    let graphs = [
        Graph::empty(3).unwrap(),
        Graph::path(25).unwrap(),
        Graph::cycle(24).unwrap(),
        Graph::complete(5).unwrap(),
        Graph::petersen(),
        Graph::from_edges(4, &[[0, 1], [2, 3]]).unwrap(),
    ];
    for g in &graphs {
        let t = tutte_polynomial(g).unwrap();
        let m = u32::try_from(g.size()).unwrap();
        let want = i128::from(1_u32.checked_shl(m).unwrap());
        assert_eq!(t.evaluate(2, 2), Ok(want));
    }
}

/// Route P: a tree on `n` vertices is `x^{n-1}`.
#[test]
fn trees_are_powers_of_x() {
    for n in 1..=25 {
        assert_power_of_x(&Graph::path(n).unwrap());
        assert_power_of_x(&Graph::star(n).unwrap());
    }
    let branched = Graph::from_edges(6, &[[0, 1], [1, 2], [1, 3], [3, 4], [3, 5]]).unwrap();
    assert_power_of_x(&branched);
}

fn assert_power_of_x(g: &Graph) {
    let t = tutte_polynomial(g).unwrap();
    let deg = g.order() - 1;
    assert_eq!((t.x_degree(), t.y_degree()), (deg, 0));
    for i in 0..=deg {
        assert_eq!(t.coefficient(i, 0), u64::from(i == deg));
    }
}

/// Route P: `K_8` is past the edge limit, and the empty graph on 3 vertices is 1.
#[test]
fn edge_limit_and_empty() {
    assert!(matches!(
        tutte_polynomial(&Graph::complete(8).unwrap()),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    let empty = tutte_polynomial(&Graph::empty(3).unwrap()).unwrap();
    assert_eq!(
        (empty.x_degree(), empty.y_degree(), empty.coefficient(0, 0)),
        (0, 0, 1)
    );
    assert_eq!(empty.evaluate(4, 9), Ok(1));
}
