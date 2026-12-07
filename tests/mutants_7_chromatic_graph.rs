//! Boundary tests for the code facts that `docs/mutants/7-chromatic-graph.md` gives as the
//! reasons why the listed mutants are equivalent. Each value comes from exact mathematics.

use ricemath_graph_invariants::chromatic::line_graph;
use ricemath_graph_invariants::independence::domination_number;
use ricemath_graph_invariants::{Error, Graph, chromatic_number};

#[test]
fn line_graph_of_a_star_is_complete_and_has_no_loop() -> Result<(), Error> {
    // The four edges of the star K_{1,4} share the centre, so L(K_{1,4}) = K_4.
    let star = Graph::from_edges(5, &[[0, 1], [0, 2], [0, 3], [0, 4]])?;
    let l = line_graph(&star)?;
    assert_eq!(l, Graph::complete(4)?);
    for v in 0..l.order() {
        assert!(!l.has_edge(v, v));
    }
    Ok(())
}

#[test]
fn edges_of_complete_graph_32_are_ordered_pairs_without_loops() -> Result<(), Error> {
    // K_32 has 32 * 31 / 2 = 496 edges, each listed once as [u, v] with u < v.
    let g = Graph::complete(32)?;
    let edges: Vec<[usize; 2]> = g.edges().collect();
    assert_eq!(edges.len(), 496);
    assert!(edges.iter().all(|&[u, v]| u < v));
    assert_eq!(edges.first(), Some(&[0, 1]));
    assert_eq!(edges.last(), Some(&[30, 31]));
    Ok(())
}

#[test]
fn contraction_with_a_common_neighbour_keeps_one_edge() -> Result<(), Error> {
    // In the triangle 0-1-2, vertex 2 is a common neighbour of 0 and 1:
    // contracting 0 and 1 leaves the single edge {0, 1} (old label 2 moves down).
    let g = Graph::complete(3)?;
    assert_eq!(g.contract(0, 1), Graph::complete(2)?);
    Ok(())
}

#[test]
fn domination_number_of_paths_and_cycles() -> Result<(), Error> {
    // gamma(P_n) = gamma(C_n) = ceil(n / 3).
    assert_eq!(domination_number(&Graph::path(3)?)?, 1);
    assert_eq!(domination_number(&Graph::path(4)?)?, 2);
    assert_eq!(domination_number(&Graph::cycle(9)?)?, 3);
    Ok(())
}

#[test]
fn chromatic_number_of_odd_and_even_cycles() -> Result<(), Error> {
    // An even cycle is bipartite (2 colours); an odd cycle needs 3.
    assert_eq!(chromatic_number(&Graph::cycle(8)?), 2);
    assert_eq!(chromatic_number(&Graph::cycle(9)?), 3);
    Ok(())
}
