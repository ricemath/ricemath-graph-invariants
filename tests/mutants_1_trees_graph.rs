//! Boundary and representation checks for the first mutation audit.
#[cfg(test)]
mod common;

use ricemath_graph_invariants::{Error, Graph, IntPoly, TuttePoly, spanning_tree_count};

#[test]
fn large_complete_graph_tree_counts_fit_u128() {
    // Cayley's count crosses the CRT primes many times while still fitting u128.
    // These orders exercise residues whose order differs between the primes.
    for n in [27_u32, 28] {
        let g = Graph::complete(usize::try_from(n).unwrap()).unwrap();
        assert_eq!(spanning_tree_count(&g), Ok(u128::from(n).pow(n - 2)));
    }
}

#[test]
fn edge_insertions_preserve_invalid_inputs() {
    let g = Graph::path(3).unwrap();
    for (u, v) in [(1, 1), (3, 1), (1, 3), (3, 3), (usize::MAX, 0)] {
        assert_eq!(g.with_edge(u, v), g, "{u}, {v}");
    }
    assert_eq!(g.with_edge(0, 2), Graph::complete(3).unwrap());
}

#[test]
fn contraction_preserves_equal_and_invalid_labels() {
    let g = Graph::cycle(4).unwrap();
    for (u, v) in [(0, 0), (2, 2), (0, 4), (4, 0), (4, 4)] {
        assert_eq!(g.contract(u, v), g, "{u}, {v}");
    }
    // Shared neighbors survive merging, including the endpoint order reversal.
    let triangle = Graph::complete(3).unwrap();
    assert_eq!(triangle.contract(0, 1), Graph::path(2).unwrap());
    assert_eq!(triangle.contract(1, 0), Graph::path(2).unwrap());
}

#[test]
fn smallest_wheel_and_finite_edge_iteration() {
    assert_eq!(Graph::wheel(4), Graph::complete(4));
    let g = Graph::from_edges(4, &[[0, 3], [1, 2], [1, 3], [2, 3]]).unwrap();
    let mut edges = g.edges();
    for edge in [[0, 3], [1, 2], [1, 3], [2, 3]] {
        assert_eq!(edges.next(), Some(edge));
    }
    assert_eq!(edges.next(), None);
    assert_eq!(edges.next(), None);
}

#[test]
fn coefficient_capacity_is_inclusive() {
    let coefficients = [1; 33];
    let p = IntPoly::from_coefficients(&coefficients).unwrap();
    assert_eq!(p.degree(), 32);
    assert_eq!(p.coefficients(), &coefficients);
    assert!(matches!(
        IntPoly::from_coefficients(&[0; 34]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    for (dx, dy) in [(24, 0), (0, 24)] {
        let p = TuttePoly::from_coefficients(dx, dy, &[1; 25]).unwrap();
        assert_eq!((p.x_degree(), p.y_degree()), (dx, dy));
        assert_eq!(p.coefficient(dx, dy), 1);
    }
    // Matching lengths isolate each degree check from the length check.
    for (dx, dy) in [(25, 0), (0, 25), (usize::MAX, 0), (0, usize::MAX)] {
        assert!(matches!(
            TuttePoly::from_coefficients(dx, dy, &[0; 26]),
            Err(Error::InvalidInput { name: "c", .. })
        ));
    }
}
