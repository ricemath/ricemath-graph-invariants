//! probe
use ricemath_graph_invariants::{charpoly::*, chromatic::*, independence::*, matching::*, metric::*, trees::*, tutte::*, *};
use std::time::Instant;
macro_rules! t { ($g:expr, $($f:ident),+) => { $( { eprintln!("run {}", stringify!($f)); let s = Instant::now(); let _ = format!("{:?}", $f($g)); let e = s.elapsed().as_secs_f64(); if e > 0.2 { eprintln!("SLOW {} {:.1}", stringify!($f), e); } } )+ } }
#[test] fn probe() {
  for (i, g) in [Graph::empty(32).unwrap(), Graph::path(32).unwrap(), Graph::star(32).unwrap()].iter().enumerate() {
    eprintln!("graph {i}");
    t!(g, characteristic_polynomial, laplacian_characteristic_polynomial, signless_laplacian_characteristic_polynomial, distance_characteristic_polynomial, seidel_characteristic_polynomial, chromatic_number, line_graph, chromatic_index, acyclic_orientation_count, independence_polynomial, clique_polynomial, independence_number, clique_number, domination_number, independent_domination_number, vertex_cover_number, matching_polynomial, perfect_matching_count, matching_number, hosoya_index, edge_cover_number, component_count, diameter, radius, wiener_index, girth, triangle_count, center, periphery, is_bipartite, odd_girth, hyper_wiener_index, degree_distance, gutman_index, spanning_tree_count, tutte_polynomial, flow_polynomial, reliability_polynomial);
  }
}
