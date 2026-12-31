//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//! Covered here besides the calls below: `graph_empty graph_from_edges graph_path graph_cycle graph_complete
//! graph_complete_bipartite graph_star graph_wheel graph_hypercube graph_grid graph_petersen error_kind
//! error_kind_name version` (the C names of the `Graph` constructors, of the error and of `VERSION`).

#[cfg(test)]
mod common;

use core::fmt::Debug;
use ricemath_graph_invariants::{
    charpoly::*, chromatic::*, families::*, independence::*, matching::*, metric::*, spectrum::*,
    trees::*, tutte::*, *,
};
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

/// A graph with unequal degrees: a 5-cycle with a chord and a pendant path.
fn sample() -> Graph {
    Graph::from_edges(
        8,
        &[
            [0, 1],
            [1, 2],
            [2, 3],
            [3, 4],
            [4, 0],
            [1, 4],
            [4, 5],
            [5, 6],
            [6, 7],
        ],
    )
    .unwrap()
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn calls_1() -> Vec<(&'static str, String)> {
    pins! {
        characteristic_polynomial(&Graph::petersen());
        characteristic_polynomial(&sample());
        laplacian_characteristic_polynomial(&Graph::petersen());
        laplacian_characteristic_polynomial(&sample());
        signless_laplacian_characteristic_polynomial(&Graph::petersen());
        signless_laplacian_characteristic_polynomial(&sample());
        distance_characteristic_polynomial(&Graph::petersen());
        distance_characteristic_polynomial(&sample());
        seidel_characteristic_polynomial(&Graph::petersen());
        seidel_characteristic_polynomial(&sample());
        chromatic_polynomial(&Graph::petersen());
        chromatic_polynomial(&sample());
        chromatic_number(&Graph::petersen());
        chromatic_number(&sample());
        line_graph(&Graph::petersen());
        line_graph(&sample());
        chromatic_index(&Graph::petersen());
        chromatic_index(&sample());
        acyclic_orientation_count(&Graph::petersen());
        acyclic_orientation_count(&sample());
        independence_polynomial(&Graph::petersen());
        independence_polynomial(&sample());
        clique_polynomial(&Graph::petersen());
        clique_polynomial(&sample());
        independence_number(&Graph::petersen());
        independence_number(&sample());
        clique_number(&Graph::petersen());
        clique_number(&sample());
        domination_polynomial(&Graph::petersen());
        domination_polynomial(&sample());
        domination_number(&Graph::petersen());
        domination_number(&sample());
        independent_domination_number(&Graph::petersen());
        independent_domination_number(&sample());
        vertex_cover_number(&Graph::petersen());
        vertex_cover_number(&sample());
        matching_polynomial(&Graph::petersen());
        matching_polynomial(&sample());
        perfect_matching_count(&Graph::petersen());
        perfect_matching_count(&sample());
    }
    .to_vec()
}

fn calls_2() -> Vec<(&'static str, String)> {
    pins! {
        matching_number(&Graph::petersen());
        matching_number(&sample());
        hosoya_index(&Graph::petersen());
        hosoya_index(&sample());
        edge_cover_number(&Graph::petersen());
        edge_cover_number(&sample());
        component_count(&Graph::petersen());
        component_count(&sample());
        diameter(&Graph::petersen());
        diameter(&sample());
        radius(&Graph::petersen());
        radius(&sample());
        wiener_index(&Graph::petersen());
        wiener_index(&sample());
        girth(&Graph::petersen());
        girth(&sample());
        triangle_count(&Graph::petersen());
        triangle_count(&sample());
        center(&Graph::petersen());
        center(&sample());
        periphery(&Graph::petersen());
        periphery(&sample());
        is_bipartite(&Graph::petersen());
        is_bipartite(&sample());
        odd_girth(&Graph::petersen());
        odd_girth(&sample());
        hyper_wiener_index(&Graph::petersen());
        hyper_wiener_index(&sample());
        degree_distance(&Graph::petersen());
        degree_distance(&sample());
        gutman_index(&Graph::petersen());
        gutman_index(&sample());
        spanning_tree_count(&Graph::petersen());
        spanning_tree_count(&sample());
        tutte_polynomial(&Graph::petersen());
        tutte_polynomial(&sample());
        flow_polynomial(&Graph::petersen());
        flow_polynomial(&sample());
        reliability_polynomial(&Graph::petersen());
        reliability_polynomial(&sample());
    }
    .to_vec()
}

fn calls_3() -> Vec<(&'static str, String)> {
    pins! {
        walk_count(&Graph::petersen(), 5);
        walk_count(&sample(), 7);
        closed_walk_count(&Graph::petersen(), 6);
        closed_walk_count(&sample(), 4);
        proper_colouring_count(&Graph::petersen(), 4);
        proper_colouring_count(&sample(), 5);
        eccentricity(&Graph::petersen(), 3);
        eccentricity(&sample(), 7);
        with(&[[0; 2]; 12], |out| maximum_matching(&sample(), out));
        with(&[[0; 2]; 12], |out| maximum_matching(&Graph::petersen(), out));
        labeled_graph_count(11);
        labeled_graph_count(23);
        connected_labeled_graph_count(11);
        connected_labeled_graph_count(23);
        labeled_tree_count(11);
        labeled_tree_count(23);
        unlabeled_graph_count(11);
        unlabeled_graph_count(23);
        unlabeled_tree_count(11);
        unlabeled_tree_count(23);
        labeled_rooted_tree_count(11);
        labeled_rooted_tree_count(23);
        labeled_forest_count(11);
        labeled_forest_count(23);
        unlabeled_rooted_tree_count(11);
        unlabeled_rooted_tree_count(23);
        unlabeled_connected_graph_count(11);
        unlabeled_connected_graph_count(23);
        unlabeled_forest_count(11);
        unlabeled_forest_count(23);
        labeled_even_graph_count(11);
        labeled_even_graph_count(23);
        labeled_bicoloured_graph_count(11);
        labeled_bicoloured_graph_count(23);
        with(&[0.0_f64; 10], |out| adjacency_spectrum(&sample(), out));
        with(&[0.0_f32; 10], |out| adjacency_spectrum(&sample(), out));
        with(&[0.0_f64; 10], |out| adjacency_spectrum(&Graph::petersen(), out));
        with(&[0.0_f64; 10], |out| laplacian_spectrum(&sample(), out));
        with(&[0.0_f32; 10], |out| laplacian_spectrum(&sample(), out));
        with(&[0.0_f64; 10], |out| laplacian_spectrum(&Graph::petersen(), out));
    }
    .to_vec()
}

fn calls_4() -> Vec<(&'static str, String)> {
    pins! {
        with(&[0.0_f64; 10], |out| signless_laplacian_spectrum(&sample(), out));
        with(&[0.0_f32; 10], |out| signless_laplacian_spectrum(&sample(), out));
        with(&[0.0_f64; 10], |out| signless_laplacian_spectrum(&Graph::petersen(), out));
        with(&[0.0_f64; 10], |out| normalized_laplacian_spectrum(&sample(), out));
        with(&[0.0_f32; 10], |out| normalized_laplacian_spectrum(&sample(), out));
        with(&[0.0_f64; 10], |out| normalized_laplacian_spectrum(&Graph::petersen(), out));
        Graph::empty(5);
        Graph::from_edges(4, &[[0, 1], [2, 3]]);
        Graph::path(9);
        Graph::cycle(9);
        Graph::complete(6);
        Graph::complete_bipartite(3, 5);
        Graph::star(7);
        Graph::wheel(7);
        Graph::hypercube(4);
        Graph::grid(3, 5);
        Graph::petersen();
        sample().complement();
        sample().without_edge(1, 4);
        sample().with_edge(0, 7);
        sample().without_vertex(4);
        sample().contract(4, 5);
        sample().edges().collect::<Vec<_>>();
        sample().order();
        sample().size();
        sample().has_edge(4, 5);
        sample().neighbors(4);
        sample().degree(4);
        sample().vertex_set();
        IntPoly::from_coefficients(&[3, -7, 0, 11]).map(|p| (p.coefficients().to_vec(), p.coefficient(3), p.degree(), p.evaluate(-13)));
        TuttePoly::from_coefficients(1, 2, &[1, 2, 3, 4, 5, 6]).map(|p| (p.coefficient(1, 2), p.x_degree(), p.y_degree(), p.evaluate(-3, 7)));
        VERSION;
        Error::InvalidInput { name: "n", reason: "x" };
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let parts: Vec<Vec<(&'static str, String)>> = vec![calls_1(), calls_2(), calls_3(), calls_4()];
    for (call, result) in parts.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
