//! Boundary tests for the code facts that `docs/mutants/8-independence-chromatic.md` gives as
//! the reasons why the listed mutants are equivalent. Each value comes from exact mathematics.

use ricemath_graph_invariants::families::{labeled_tree_count, unlabeled_tree_count};
use ricemath_graph_invariants::independence::{
    domination_polynomial, independence_polynomial, independent_domination_number,
};
use ricemath_graph_invariants::matching::{matching_number, maximum_matching};
use ricemath_graph_invariants::{Error, Graph, chromatic_number};

#[test]
fn tree_counts_at_the_shortcut_boundaries() -> Result<(), Error> {
    // Cayley: n^(n-2) labeled trees; 2^0 = 1, 3^1 = 3, 4^2 = 16.
    assert_eq!(labeled_tree_count(2)?, 1);
    assert_eq!(labeled_tree_count(3)?, 3);
    assert_eq!(labeled_tree_count(4)?, 16);
    // Tree shapes: one on 3 vertices (path), two on 4 (path, star), three on 5.
    assert_eq!(unlabeled_tree_count(3)?, 1);
    assert_eq!(unlabeled_tree_count(4)?, 2);
    assert_eq!(unlabeled_tree_count(5)?, 3);
    Ok(())
}

#[test]
fn independent_domination_where_the_shortcut_decides() -> Result<(), Error> {
    // Star K_{1,3}: the centre alone dominates. Empty graph on 3 vertices: all 3 are needed.
    assert_eq!(
        independent_domination_number(&Graph::complete_bipartite(1, 3)?),
        1
    );
    assert_eq!(independent_domination_number(&Graph::empty(3)?), 3);
    // Path P_4 needs 2; cycle C_6 needs 2 (vertices 0 and 3).
    assert_eq!(independent_domination_number(&Graph::path(4)?), 2);
    assert_eq!(independent_domination_number(&Graph::cycle(6)?), 2);
    Ok(())
}

#[test]
fn closed_neighbourhood_polynomials_of_small_paths() -> Result<(), Error> {
    // P_3 (0-1-2): independent sets {}, 3 singletons, {0,2}: 1 + 3x + x^2.
    let i = independence_polynomial(&Graph::path(3)?);
    assert_eq!(i.coefficients(), &[1, 3, 1]);
    // Dominating sets of P_3: {1}, {0,1}, {1,2}, {0,2}, {0,1,2}: x + 3x^2 + x^3.
    let d = domination_polynomial(&Graph::path(3)?)?;
    assert_eq!(d.coefficients(), &[0, 1, 3, 1]);
    Ok(())
}

#[test]
fn matching_size_reaches_the_half_order_bound() -> Result<(), Error> {
    // K_4 and C_6 have perfect matchings; P_5 and K_{1,3} do not.
    assert_eq!(matching_number(&Graph::complete(4)?), 2);
    assert_eq!(matching_number(&Graph::path(5)?), 2);
    assert_eq!(matching_number(&Graph::complete_bipartite(1, 3)?), 1);
    let c6 = Graph::cycle(6)?;
    let mut out = [[0; 2]; 3];
    assert_eq!(maximum_matching(&c6, &mut out), Ok(3));
    let mut seen = [false; 6];
    for [u, v] in out {
        assert!(u < v && c6.has_edge(u, v));
        assert!(!seen[u] && !seen[v]);
        seen[u] = true;
        seen[v] = true;
    }
    Ok(())
}

#[test]
fn vertex_removal_and_contraction_keep_the_right_edges() -> Result<(), Error> {
    // P_5 without its middle vertex is two disjoint edges.
    let split = Graph::path(5)?.without_vertex(2);
    assert_eq!(split, Graph::from_edges(4, &[[0, 1], [2, 3]])?);
    // K_4 with an edge contracted is K_3: the common neighbours stay joined once.
    assert_eq!(Graph::complete(4)?.contract(0, 1), Graph::complete(3)?);
    // C_4 with an edge contracted is K_3.
    assert_eq!(Graph::cycle(4)?.contract(0, 1), Graph::complete(3)?);
    for g in [split, Graph::complete(4)?.contract(0, 1)] {
        for v in 0..g.order() {
            assert!(!g.has_edge(v, v));
        }
    }
    Ok(())
}

#[test]
fn chromatic_numbers_of_small_families() -> Result<(), Error> {
    // Odd cycle 3, even cycle 2, complete graph n, bipartite 2.
    assert_eq!(chromatic_number(&Graph::cycle(7)?), 3);
    assert_eq!(chromatic_number(&Graph::cycle(8)?), 2);
    assert_eq!(chromatic_number(&Graph::complete(6)?), 6);
    assert_eq!(chromatic_number(&Graph::complete_bipartite(3, 4)?), 2);
    Ok(())
}
