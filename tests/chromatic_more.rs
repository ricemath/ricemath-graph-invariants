//! Exact replay and identities for edge colouring and colouring counts.
#[cfg(test)]
mod common;
use ricemath_graph_invariants::chromatic::{
    acyclic_orientation_count, chromatic_index, line_graph, proper_colouring_count,
};
use ricemath_graph_invariants::{Error, Graph};

#[test]
fn empty_and_limits() {
    let g = Graph::empty(0).unwrap();
    assert_eq!(line_graph(&g), Ok(g));
    assert_eq!(chromatic_index(&g), Ok(0));
    assert_eq!(proper_colouring_count(&g, 0), Ok(1));
    assert_eq!(acyclic_orientation_count(&g), Ok(1));
    let g = Graph::complete(9).unwrap();
    assert!(matches!(
        line_graph(&g),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        chromatic_index(&g),
        Err(Error::InvalidInput { name: "g", .. })
    ));
    assert!(matches!(
        proper_colouring_count(&Graph::empty(32).unwrap(), u32::MAX),
        Err(Error::NoValue { .. })
    ));
}
