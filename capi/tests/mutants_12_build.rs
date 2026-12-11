//! C caller evidence for `build` (see docs/mutants/capi-12-build.md).
use ricemath_graph_invariants::{Graph, chromatic};
use ricemath_graph_invariants_capi as capi;

#[test]
fn every_graph_on_four_vertices_has_the_core_chromatic_result_through_build() {
    for mask in 0..64_u32 {
        let mut core = Graph::empty(4).unwrap();
        let mut g = capi::RmGraphinvGraph {
            n: 4,
            adjacency: [0; 32],
        };
        let mut bit = 0;
        for u in 0..4 {
            for v in (u + 1)..4 {
                if mask & (1 << bit) != 0 {
                    core = core.with_edge(u, v);
                    g.adjacency[u] |= 1 << v;
                    g.adjacency[v] |= 1 << u;
                }
                bit += 1;
            }
        }
        let built = capi::build(&g).unwrap();
        assert_eq!(built, core);
        assert_eq!(capi::graph_of(&built).adjacency, g.adjacency);
        let _ = chromatic::chromatic_polynomial(&built);
    }
}

#[test]
fn a_set_diagonal_bit_or_missing_reverse_bit_is_rejected() {
    let mut g = capi::RmGraphinvGraph {
        n: 3,
        adjacency: [0; 32],
    };
    g.adjacency[1] = 1 << 1;
    assert!(capi::build(&g).is_err());
    g.adjacency[1] = 1 << 2;
    assert!(capi::build(&g).is_err());
    g.adjacency[2] = 1 << 1;
    assert!(capi::build(&g).is_ok());
}
