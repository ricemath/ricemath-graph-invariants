//! C caller evidence for `build` (see docs/mutants/capi-13-build.md).
use ricemath_graph_invariants::Graph;
use ricemath_graph_invariants_capi as capi;

#[test]
fn a_set_loop_bit_is_refused_and_each_pair_is_added_once() {
    let mut g = capi::RmGraphinvGraph {
        n: 3,
        adjacency: [0; 32],
    };
    g.adjacency[1] = 1 << 1;
    assert!(capi::build(&g).is_err());
    g.adjacency[1] = 0b101;
    g.adjacency[0] = 0b010;
    g.adjacency[2] = 0b010;
    let core = Graph::empty(3).unwrap().with_edge(0, 1).with_edge(1, 2);
    assert_eq!(capi::build(&g).unwrap(), core);
}
