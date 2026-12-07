//! Edge reconstruction evidence for the comparison in `build` (see docs/mutants/capi-8-build.md).
use ricemath_graph_invariants::{Error, Graph};
use ricemath_graph_invariants_capi as capi;

fn set_bit(adjacency: &mut [u32; 32], u: usize, v: usize) {
    if let Some(row) = adjacency.get_mut(u) {
        *row |= 1 << v;
    }
}

fn plain(n: u32, edges: &[(usize, usize)]) -> capi::RmGraphinvGraph {
    let mut adjacency = [0_u32; 32];
    for &(u, v) in edges {
        set_bit(&mut adjacency, u, v);
        set_bit(&mut adjacency, v, u);
    }
    capi::RmGraphinvGraph { n, adjacency }
}

fn core_graph(n: usize, edges: &[(usize, usize)]) -> Result<Graph, Error> {
    let mut g = Graph::empty(n)?;
    for &(u, v) in edges {
        g = g.with_edge(u, v);
    }
    Ok(g)
}

fn check_round_trip(n: u32, edges: &[(usize, usize)]) {
    let g = plain(n, edges);
    let built = capi::build(&g);
    let order = usize::try_from(n).unwrap_or(usize::MAX);
    assert_eq!(built, core_graph(order, edges), "{edges:?}");
    assert_eq!(built.map(|b| capi::graph_of(&b)), Ok(g), "{edges:?}");
    assert_eq!(built.map(|b| b.size()), Ok(edges.len()), "{edges:?}");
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
        check_round_trip(5, &edges);
    }
}

#[test]
fn edges_at_the_top_vertex_of_order_32_round_trip() {
    let edges: Vec<(usize, usize)> = (0..31).map(|u| (u, 31)).chain([(30, 29)]).collect();
    check_round_trip(32, &edges);
}

#[test]
fn one_sided_and_diagonal_bits_are_rejected_in_both_triangles() {
    for (u, v) in [
        (0_usize, 1_usize),
        (1, 0),
        (31, 30),
        (30, 31),
        (4, 4),
        (31, 31),
    ] {
        let mut g = plain(32, &[]);
        set_bit(&mut g.adjacency, u, v);
        let err = capi::build(&g);
        assert!(
            matches!(err, Err(Error::InvalidInput { name: "g", .. })),
            "{u} {v}: {err:?}"
        );
    }
}
