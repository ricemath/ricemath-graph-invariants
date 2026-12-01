//! Tests of the independence and clique polynomials and numbers: fixture replay and route P.

#[cfg(test)]
mod common;

use ricemath_graph_invariants::independence::{
    clique_number, clique_polynomial, independence_number, independence_polynomial,
};
use ricemath_graph_invariants::Graph;

#[test]
fn replay_independence_polynomial() {
    let r = common::replay_exact("independence_polynomial", |g, _| {
        Ok(common::poly(&independence_polynomial(g)))
    });
    assert_eq!((r.rows, r.error_rows), (41, 0));
}

#[test]
fn replay_clique_polynomial() {
    let r = common::replay_exact("clique_polynomial", |g, _| {
        Ok(common::poly(&clique_polynomial(g)))
    });
    assert_eq!((r.rows, r.error_rows), (41, 0));
}

#[test]
fn replay_independence_number() {
    let r = common::replay_exact("independence_number", |g, _| {
        Ok(common::one(independence_number(g)))
    });
    assert_eq!((r.rows, r.error_rows), (41, 0));
}

#[test]
fn replay_clique_number() {
    let r = common::replay_exact("clique_number", |g, _| {
        Ok(common::one(clique_number(g)))
    });
    assert_eq!((r.rows, r.error_rows), (41, 0));
}

/// Coefficients of `(1 + x)^n`, from `x^0` up.
fn one_plus_x_power(n: usize) -> Vec<i128> {
    let mut coeff = vec![0_i128; n + 1];
    coeff[0] = 1;
    for k in 1..=n {
        let factor = i128::try_from(n - k + 1).unwrap();
        let denom = i128::try_from(k).unwrap();
        coeff[k] = coeff[k - 1] * factor / denom;
    }
    coeff
}

/// `1 + n x` as stored by [`IntPoly`](ricemath_graph_invariants::IntPoly): `1` when `n` is 0.
fn one_plus_nx(n: usize) -> Vec<i128> {
    if n == 0 {
        vec![1]
    } else {
        vec![1, i128::try_from(n).unwrap()]
    }
}

/// `F(n)` with `F(0) = 0` and `F(1) = 1`.
fn fibonacci(n: usize) -> i128 {
    let mut prev = 0_i128;
    let mut curr = 1_i128;
    for _ in 0..n {
        let next = prev.checked_add(curr).unwrap();
        prev = curr;
        curr = next;
    }
    prev
}

fn sample_graphs() -> Vec<Graph> {
    vec![
        Graph::empty(0).unwrap(),
        Graph::empty(1).unwrap(),
        Graph::empty(5).unwrap(),
        Graph::complete(4).unwrap(),
        Graph::path(8).unwrap(),
        Graph::cycle(9).unwrap(),
        Graph::star(7).unwrap(),
        Graph::wheel(6).unwrap(),
        Graph::complete_bipartite(3, 4).unwrap(),
        Graph::petersen(),
        Graph::hypercube(3).unwrap(),
        Graph::grid(3, 3).unwrap(),
        Graph::from_edges(4, &[[0, 1], [2, 3]]).unwrap(),
        Graph::from_edges(5, &[[0, 1], [1, 2], [0, 2], [3, 4]]).unwrap(),
    ]
}

/// Route P: `K_n` is `1 + n x` and its clique polynomial is `(1 + x)^n`; the empty graph is
/// `(1 + x)^n` and its clique polynomial is `1 + n x`.
#[test]
fn route_p_complete_and_empty() {
    for n in 0..=32 {
        let complete = Graph::complete(n).unwrap();
        let empty = Graph::empty(n).unwrap();
        let linear = one_plus_nx(n);
        let binomial = one_plus_x_power(n);
        assert_eq!(common::poly(&independence_polynomial(&complete)), linear);
        assert_eq!(common::poly(&clique_polynomial(&empty)), linear);
        assert_eq!(common::poly(&independence_polynomial(&empty)), binomial);
        assert_eq!(common::poly(&clique_polynomial(&complete)), binomial);
        let alpha = if n == 0 { 0 } else { 1 };
        assert_eq!(independence_number(&complete), alpha);
        assert_eq!(clique_number(&empty), alpha);
        assert_eq!(independence_number(&empty), n);
        assert_eq!(clique_number(&complete), n);
    }
}

/// Route P: `I(P_n, 1)` is the Fibonacci number `F(n + 2)`.
#[test]
fn route_p_path_fibonacci() {
    for n in 1..=20 {
        let value = independence_polynomial(&Graph::path(n).unwrap())
            .evaluate(1)
            .unwrap();
        assert_eq!(value, fibonacci(n + 2), "path {n}");
    }
}

/// Route P: the coefficient of `x` is `n`, and the coefficient of `x^2` in the clique
/// polynomial is the number of edges.
#[test]
fn route_p_clique_x2_is_size() {
    for g in sample_graphs() {
        let n = i128::try_from(g.order()).unwrap();
        let m = i128::try_from(g.size()).unwrap();
        let pairs = n * (n - 1) / 2;
        assert_eq!(independence_polynomial(&g).coefficient(0), 1);
        assert_eq!(clique_polynomial(&g).coefficient(0), 1);
        assert_eq!(independence_polynomial(&g).coefficient(1), n);
        assert_eq!(clique_polynomial(&g).coefficient(1), n);
        assert_eq!(clique_polynomial(&g).coefficient(2), m);
        assert_eq!(independence_polynomial(&g).coefficient(2), pairs - m);
    }
}

/// Route P: the Petersen graph has independence number 4 and clique number 2.
#[test]
fn route_p_petersen() {
    let g = Graph::petersen();
    assert_eq!(independence_number(&g), 4);
    assert_eq!(clique_number(&g), 2);
}

/// Route P: the clique polynomial of `g` is the independence polynomial of the complement.
#[test]
fn route_p_complement() {
    for g in sample_graphs() {
        assert_eq!(
            clique_polynomial(&g),
            independence_polynomial(&g.complement())
        );
        assert_eq!(
            independence_number(&g),
            independence_polynomial(&g).degree()
        );
        assert_eq!(clique_number(&g), clique_polynomial(&g).degree());
    }
}
