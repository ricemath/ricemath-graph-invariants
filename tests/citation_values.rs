//! Checks of the starting equations used in the derivations of `docs/methods/`. Each value is
//! computed here from the stated formula by hand-sized arithmetic, not from a fixture.

#[cfg(test)]
mod common;

use ricemath_graph_invariants::Graph;
use ricemath_graph_invariants::charpoly::{
    characteristic_polynomial, laplacian_characteristic_polynomial,
};
use ricemath_graph_invariants::chromatic::acyclic_orientation_count;
use ricemath_graph_invariants::families::{
    labeled_forest_count, labeled_rooted_tree_count, labeled_tree_count,
    unlabeled_connected_graph_count, unlabeled_forest_count, unlabeled_graph_count,
    unlabeled_rooted_tree_count, unlabeled_tree_count,
};
use ricemath_graph_invariants::independence::independent_domination_number;
use ricemath_graph_invariants::spectrum::laplacian_spectrum;
use ricemath_graph_invariants::trees::spanning_tree_count;
use ricemath_graph_invariants::tutte::{flow_polynomial, reliability_polynomial};

/// Spectrum of L of the path P3: trace L = 2m = 4 and trace L^2 = sum of deg^2 + 2m = 10.
#[test]
fn spectrum_traces() {
    let g = Graph::path(3).unwrap();
    let mut out = [0.0_f64; 3];
    assert_eq!(laplacian_spectrum(&g, &mut out), Ok(3));
    let s: f64 = out.iter().sum();
    let q: f64 = out.iter().map(|x| x * x).sum();
    assert!((s - 4.0).abs() < 1e-12, "{s}");
    assert!((q - 10.0).abs() < 1e-12, "{q}");
}

/// det(x I - L) of P3 is x (x - 1) (x - 3) = x^3 - 4 x^2 + 3 x; the adjacency polynomial of
/// K3 is (x - 2)(x + 1)^2 = x^3 - 3 x - 2.
#[test]
fn charpoly_values() {
    let p = laplacian_characteristic_polynomial(&Graph::path(3).unwrap()).unwrap();
    assert_eq!(p.coefficients(), &[0, 3, -4, 1]);
    let a = characteristic_polynomial(&Graph::complete(3).unwrap()).unwrap();
    assert_eq!(a.coefficients(), &[-2, -3, 0, 1]);
}

/// Matrix-tree theorem: K4 has 4^2 = 16 spanning trees; Cayley counts n^(n-2), n^(n-1);
/// forests on 4 labelled vertices: f(4) = 38.
#[test]
fn tree_counts() {
    assert_eq!(spanning_tree_count(&Graph::complete(4).unwrap()), Ok(16));
    assert_eq!(labeled_tree_count(5), Ok(125));
    assert_eq!(labeled_rooted_tree_count(5), Ok(625));
    assert_eq!(labeled_forest_count(4), Ok(38));
}

/// Triangle: 3! = 6 acyclic orientations; flow polynomial x - 1 (a cycle); reliability
/// p^3 + 3 p^2 (1 - p) = 3 p^2 - 2 p^3.
#[test]
fn tutte_identities() {
    let k3 = Graph::complete(3).unwrap();
    assert_eq!(acyclic_orientation_count(&k3), Ok(6));
    assert_eq!(flow_polynomial(&k3).unwrap().coefficients(), &[-1, 1]);
    assert_eq!(
        reliability_polynomial(&k3).unwrap().coefficients(),
        &[0, 0, 3, -2]
    );
}

/// Smallest maximal independent set: P4 has {2,3}-type sets of size 2, K_{1,3} has size 1.
#[test]
fn independent_domination() {
    assert_eq!(independent_domination_number(&Graph::path(4).unwrap()), 2);
    assert_eq!(
        independent_domination_number(&Graph::complete_bipartite(1, 3).unwrap()),
        1
    );
}

/// Burnside and Euler transform counts (n = 4 graphs: 11; connected: 6; rooted trees n = 5:
/// 9; trees n = 6: 6; forests n = 5: 10).
#[test]
fn unlabeled_counts() {
    assert_eq!(unlabeled_graph_count(4), Ok(11));
    assert_eq!(unlabeled_connected_graph_count(4), Ok(6));
    assert_eq!(unlabeled_rooted_tree_count(5), Ok(9));
    assert_eq!(unlabeled_tree_count(6), Ok(6));
    assert_eq!(unlabeled_forest_count(5), Ok(10));
}
