//! Edge reconstruction evidence for the comparison in `build` (see docs/mutants/capi-8-build.md).
use ricemath_graph_invariants::{Error, Graph};
use ricemath_graph_invariants_capi as capi;

fn plain(n: u32, edges: &[(usize, usize)]) -> capi::RmGraphinvGraph {
    let mut adjacency = [0_u32; 32];
    for &(u, v) in edges {
        adjacency[u] |= 1 << v;
        adjacency[v] |= 1 << u;
    }
    capi::RmGraphinvGraph { n, adjacency }
}

fn core_graph(n: usize, edges: &[(usize, usize)]) -> Graph {
    let mut g = Graph::empty(n).expect("order at most 32");
    for &(u, v) in edges {
        g = g.with_edge(u, v);
    }
    g
}

#[test]
fn every_graph_on_five_vertices_round_trips_through_build() {
    let pairs: Vec<(usize, usize)> = (0..5)
        .flat_map(|u| ((u + 1)..5).map(move |v| (u, v)))
        .collect();
    for mask in 0_u32..(1 << pairs.len()) {
        let edges: Vec<(usize, usize)> = pairs
            .iter()
            .enumerate()
            .filter(|(k, _)| mask & (1 << k) != 0)
            .map(|(_, &p)| p)
            .collect();
        let g = plain(5, &edges);
        let built = capi::build(&g).expect("valid symmetric adjacency");
        assert_eq!(built, core_graph(5, &edges), "mask {mask}");
        assert_eq!(capi::graph_of(&built), g, "mask {mask}");
        assert_eq!(built.size(), edges.len(), "mask {mask}");
    }
}

#[test]
fn edges_at_the_top_vertex_of_order_32_round_trip() {
    let edges: Vec<(usize, usize)> = (0..31).map(|u| (u, 31)).chain([(30, 29)]).collect();
    let g = plain(32, &edges);
    let built = capi::build(&g).expect("valid symmetric adjacency");
    assert_eq!(built, core_graph(32, &edges));
    assert_eq!(capi::graph_of(&built), g);
    assert_eq!(built.size(), 32);
}

#[test]
fn one_sided_and_diagonal_bits_are_rejected_in_both_triangles() {
    for (u, v) in [(0_usize, 1_usize), (1, 0), (31, 30), (30, 31), (4, 4), (31, 31)] {
        let mut g = plain(32, &[]);
        g.adjacency[u] |= 1 << v;
        let err = capi::build(&g).expect_err("one-sided or diagonal bit");
        assert!(
            matches!(err, Error::InvalidInput { name: "g", .. }),
            "{u} {v}: {err:?}"
        );
    }
}
