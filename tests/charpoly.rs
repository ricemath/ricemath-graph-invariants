//! Tests of the characteristic polynomials: the replay of every fixture row, and the route P
//! checks (edge and triangle coefficients, Kirchhoff, closed forms, the empty graph, overflow).

#[cfg(test)]
mod common;

use ricemath_graph_invariants::charpoly::{
    characteristic_polynomial, laplacian_characteristic_polynomial,
};
use ricemath_graph_invariants::{Error, Graph, spanning_tree_count};

#[test]
fn replay() {
    let r = common::replay_exact("characteristic_polynomial", |g, _| {
        characteristic_polynomial(g).map(|p| common::poly(&p))
    });
    assert_eq!((r.rows, r.error_rows), (51, 0));
    let r = common::replay_exact("laplacian_characteristic_polynomial", |g, _| {
        laplacian_characteristic_polynomial(g).map(|p| common::poly(&p))
    });
    assert_eq!((r.rows, r.error_rows), (51, 3));
}

/// Route P: the coefficient of `x^(n-2)` of `det(x I - A)` is `-m`, and the coefficient of
/// `x^(n-3)` is `-2` times the number of triangles.
#[test]
fn adjacency_edge_and_triangle_coefficients() {
    for g in [
        Graph::petersen(),
        Graph::wheel(7).unwrap(),
        Graph::grid(3, 3).unwrap(),
    ] {
        let n = g.order();
        assert!(n >= 3, "{g:?}");
        let m = i128::try_from(g.size()).unwrap();
        let triangles = i128::try_from(triangle_count(&g)).unwrap();
        let p = characteristic_polynomial(&g).unwrap();
        assert_eq!(p.coefficient(n - 2), -m, "{g:?}");
        assert_eq!(p.coefficient(n - 3), -2 * triangles, "{g:?}");
    }
}

/// Route P: the constant term of `det(x I - L)` is 0, and the coefficient of `x` is
/// `(-1)^(n-1) * n * spanning_tree_count` on four connected graphs.
#[test]
fn laplacian_constant_and_tree_coefficient() {
    for g in [
        Graph::path(5).unwrap(),
        Graph::cycle(6).unwrap(),
        Graph::complete(5).unwrap(),
        Graph::petersen(),
    ] {
        let n = g.order();
        let trees = spanning_tree_count(&g).unwrap();
        let mag = i128::try_from(n).unwrap() * i128::try_from(trees).unwrap();
        let signed = if n % 2 == 0 { -mag } else { mag };
        let p = laplacian_characteristic_polynomial(&g).unwrap();
        assert_eq!(p.coefficient(0), 0, "{g:?}");
        assert_eq!(p.coefficient(1), signed, "{g:?}");
    }
}

/// Route P: `K_4` gives `(x - 3) (x + 1)^3` for `A` and `x (x - 4)^3` for `L`.
#[test]
fn complete_4_closed_forms() {
    let g = Graph::complete(4).unwrap();
    let adjacency = mul(&power_linear(1, 3), &[-3, 1]);
    let laplacian = mul(&[0, 1], &power_linear(-4, 3));
    assert_eq!(
        characteristic_polynomial(&g).unwrap().coefficients(),
        adjacency.as_slice()
    );
    assert_eq!(
        laplacian_characteristic_polynomial(&g)
            .unwrap()
            .coefficients(),
        laplacian.as_slice()
    );
}

/// Route P: the graph with no vertex gives the constant polynomial 1.
#[test]
fn empty_graph_is_one() {
    let g = Graph::empty(0).unwrap();
    assert_eq!(characteristic_polynomial(&g).unwrap().coefficients(), &[1]);
    assert_eq!(
        laplacian_characteristic_polynomial(&g)
            .unwrap()
            .coefficients(),
        &[1]
    );
}

/// Route P: the Laplacian polynomial of `K_32` does not fit the checked recursion.
#[test]
fn complete_32_laplacian_has_no_value() {
    let g = Graph::complete(32).unwrap();
    assert!(matches!(
        laplacian_characteristic_polynomial(&g),
        Err(Error::NoValue { .. })
    ));
}

/// The number of triangles, counted by brute force over vertex triples.
fn triangle_count(g: &Graph) -> usize {
    let n = g.order();
    let mut count = 0_usize;
    for u in 0..n {
        for v in (u + 1)..n {
            if !g.has_edge(u, v) {
                continue;
            }
            for w in (v + 1)..n {
                if g.has_edge(u, w) && g.has_edge(v, w) {
                    count += 1;
                }
            }
        }
    }
    count
}

/// The product of two polynomials (coefficients from `x^0` up).
fn mul(left: &[i128], right: &[i128]) -> Vec<i128> {
    let len = left.len() + right.len() - 1;
    let mut out = vec![0_i128; len];
    for (i, &a) in left.iter().enumerate() {
        for (j, &b) in right.iter().enumerate() {
            if let Some(slot) = out.get_mut(i + j) {
                *slot += a * b;
            }
        }
    }
    out
}

/// `(x + constant)^times`, coefficients from `x^0` up.
fn power_linear(constant: i128, times: usize) -> Vec<i128> {
    let mut poly = vec![1_i128];
    let factor = [constant, 1_i128];
    for _ in 0..times {
        poly = mul(&poly, &factor);
    }
    poly
}
