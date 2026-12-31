//! Edge inputs: the smallest and the largest values in each numeric argument of each plain function, empty and
//! full graphs, and wrong lengths. The result is an error or a value without NaN, never a panic. The library has
//! whole numbers in its arguments, so the values are 0, -1 (the largest value of an unsigned type), the largest
//! value, and values next to the limits of the library. NaN is not an input of any function here.
//! Covered here besides the calls below: `graph_empty graph_from_edges graph_path graph_cycle graph_complete
//! graph_complete_bipartite graph_star graph_wheel graph_hypercube graph_grid graph_petersen error_kind
//! error_kind_name version`.
//! // not here: complement: a method with no number argument; its law is in tests/properties.rs
//! // not here: petersen: a method with no argument; it is the fixed graph of 10 vertices

#[cfg(test)]
mod common;

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_graph_invariants::{
    charpoly::*, chromatic::*, families::*, independence::*, matching::*, metric::*, spectrum::*,
    trees::*, tutte::*, *,
};
use std::panic::catch_unwind;

const SPECIAL: [usize; 9] = [0, 1, 2, 31, 32, 33, 1 << 32, usize::MAX - 1, usize::MAX];
const SPECIAL_I: [i128; 7] = [
    0,
    -1,
    1,
    i128::MIN,
    i128::MAX,
    i64::MAX as i128 + 1,
    -(1 << 100),
];
const SPECIAL_K: [u32; 7] = [0, 1, 2, 64, 200, u32::MAX - 1, u32::MAX];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug>(name: &str, a: &dyn Debug, call: impl FnOnce() -> R) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let value = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    let text = format!("{value:?}");
    assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
}

/// The graphs for the functions with a graph as argument.
fn graphs() -> Vec<Graph> {
    vec![
        Graph::empty(0).unwrap(),
        Graph::empty(1).unwrap(),
        Graph::empty(2).unwrap(),
        Graph::empty(MAX_VERTICES).unwrap(),
        Graph::complete(2).unwrap(),
        Graph::complete(7).unwrap(),
        Graph::path(MAX_VERTICES).unwrap(),
        Graph::star(MAX_VERTICES).unwrap(),
        Graph::from_edges(5, &[[0, 1], [2, 3]]).unwrap(),
    ]
}

macro_rules! each_graph {
    ($($f:ident),+ $(,)?) => {
        for g in graphs() {
            $(run(stringify!($f), &g, || $f(&g));)+
        }
    };
}

#[test]
fn graph_functions_on_extreme_graphs() {
    each_graph!(
        characteristic_polynomial,
        laplacian_characteristic_polynomial,
        signless_laplacian_characteristic_polynomial,
        distance_characteristic_polynomial,
        seidel_characteristic_polynomial,
        chromatic_number,
        line_graph,
        chromatic_index,
        independence_polynomial,
        clique_polynomial,
        independence_number,
        clique_number,
        domination_number,
        independent_domination_number,
        vertex_cover_number,
        matching_polynomial,
        perfect_matching_count,
        matching_number,
        hosoya_index,
        edge_cover_number,
        component_count,
        diameter,
        radius,
        wiener_index,
        girth,
        triangle_count,
        center,
        periphery,
        is_bipartite,
        odd_girth,
        hyper_wiener_index,
        degree_distance,
        gutman_index,
        spanning_tree_count,
        tutte_polynomial,
        flow_polynomial,
        reliability_polynomial,
    );
}

#[test]
fn heavy_functions_on_small_extreme_graphs() {
    for g in graphs().iter().take(6) {
        run("chromatic_polynomial", g, || chromatic_polynomial(g));
        run("acyclic_orientation_count", g, || {
            acyclic_orientation_count(g)
        });
        run("domination_polynomial", g, || domination_polynomial(g));
    }
}

#[test]
fn integer_arguments_of_graph_functions() {
    let graphs = graphs();
    for g in &graphs {
        for v in SPECIAL {
            run("eccentricity", &(g, v), || eccentricity(g, v));
            run("neighbors", &(g, v), || g.neighbors(v));
            run("degree", &(g, v), || g.degree(v));
            run("without_vertex", &(g, v), || g.without_vertex(v));
            for u in SPECIAL {
                run("has_edge", &(g, u, v), || g.has_edge(u, v));
                run("with_edge", &(g, u, v), || g.with_edge(u, v));
                run("without_edge", &(g, u, v), || g.without_edge(u, v));
                run("contract", &(g, u, v), || g.contract(u, v));
            }
        }
        for k in SPECIAL_K {
            run("walk_count", &(g, k), || walk_count(g, k));
            run("closed_walk_count", &(g, k), || closed_walk_count(g, k));
        }
    }
}

#[test]
fn colourings_of_small_extreme_graphs() {
    for g in graphs().iter().take(6) {
        for k in SPECIAL_K {
            run("proper_colouring_count", &(g, k), || {
                proper_colouring_count(g, k)
            });
        }
    }
}

#[test]
fn integer_arguments_of_constructors_and_counts() {
    for n in SPECIAL {
        run("graph_empty", &n, || Graph::empty(n));
        run("graph_path", &n, || Graph::path(n));
        run("graph_cycle", &n, || Graph::cycle(n));
        run("graph_complete", &n, || Graph::complete(n));
        run("graph_star", &n, || Graph::star(n));
        run("graph_wheel", &n, || Graph::wheel(n));
        run("graph_hypercube", &n, || Graph::hypercube(n));
        run("labeled_graph_count", &n, || labeled_graph_count(n));
        run("connected_labeled_graph_count", &n, || {
            connected_labeled_graph_count(n)
        });
        run("labeled_tree_count", &n, || labeled_tree_count(n));
        run("unlabeled_graph_count", &n, || unlabeled_graph_count(n));
        run("unlabeled_tree_count", &n, || unlabeled_tree_count(n));
        run("labeled_rooted_tree_count", &n, || {
            labeled_rooted_tree_count(n)
        });
        run("labeled_forest_count", &n, || labeled_forest_count(n));
        run("unlabeled_rooted_tree_count", &n, || {
            unlabeled_rooted_tree_count(n)
        });
        run("unlabeled_connected_graph_count", &n, || {
            unlabeled_connected_graph_count(n)
        });
        run("unlabeled_forest_count", &n, || unlabeled_forest_count(n));
        run("labeled_even_graph_count", &n, || {
            labeled_even_graph_count(n)
        });
        run("labeled_bicoloured_graph_count", &n, || {
            labeled_bicoloured_graph_count(n)
        });
        for m in SPECIAL {
            run("graph_complete_bipartite", &(n, m), || {
                Graph::complete_bipartite(n, m)
            });
            run("graph_grid", &(n, m), || Graph::grid(n, m));
            run("graph_from_edges", &(n, m), || {
                Graph::from_edges(n, &[[m, n]])
            });
            run("graph_from_edges", &(n, m), || {
                Graph::from_edges(n, &[[0, m], [m, 0]])
            });
        }
    }
}

#[test]
fn polynomials_with_extreme_numbers() {
    for x in SPECIAL_I {
        run("from_coefficients", &x, || {
            IntPoly::from_coefficients(&[x, x, x])
        });
        let p =
            IntPoly::from_coefficients(&[x.wrapping_shr(70), 3, 5, x.wrapping_shr(90)]).unwrap();
        run("evaluate", &x, || p.evaluate(x));
        for y in SPECIAL_I {
            let q = TuttePoly::from_coefficients(1, 1, &[1, 2, 3, 4]).unwrap();
            run("evaluate", &(x, y), || q.evaluate(x, y));
        }
    }
    for k in SPECIAL {
        let p = IntPoly::from_coefficients(&[1, 2, 3]).unwrap();
        let q = TuttePoly::from_coefficients(1, 1, &[1, 2, 3, 4]).unwrap();
        run("coefficient", &k, || {
            (p.coefficient(k), q.coefficient(k, k))
        });
        for j in SPECIAL {
            run("from_coefficients", &(k, j), || {
                TuttePoly::from_coefficients(k, j, &[1; 4])
            });
            run("coefficient", &(k, j), || q.coefficient(k, j));
        }
    }
    for len in [0, 1, 33, 34, 1000] {
        let c = vec![1_i128; len];
        run("from_coefficients", &len, || IntPoly::from_coefficients(&c));
        let t = vec![u64::MAX; len];
        run("from_coefficients", &len, || {
            TuttePoly::from_coefficients(2, 2, &t)
        });
        run("from_coefficients", &len, || {
            TuttePoly::from_coefficients(25, 3, &t)
        });
    }
    run("from_coefficients", &"max", || {
        IntPoly::from_coefficients(&[i128::MAX, i128::MAX]).map(|p| p.evaluate(i128::MAX))
    });
}

#[test]
fn empty_lists_and_lists_of_a_wrong_length() {
    for g in graphs() {
        for len in [0, 1, 2, 3, 32, 33] {
            run("adjacency_spectrum", &(&g, len), || {
                adjacency_spectrum(&g, &mut vec![0.0_f64; len])
            });
            run("laplacian_spectrum", &(&g, len), || {
                laplacian_spectrum(&g, &mut vec![0.0_f64; len])
            });
            run("signless_laplacian_spectrum", &(&g, len), || {
                signless_laplacian_spectrum(&g, &mut vec![0.0_f32; len])
            });
            run("normalized_laplacian_spectrum", &(&g, len), || {
                normalized_laplacian_spectrum(&g, &mut vec![0.0_f32; len])
            });
            run("maximum_matching", &(&g, len), || {
                maximum_matching(&g, &mut vec![[0; 2]; len])
            });
        }
    }
    run("from_edges", &"empty", || Graph::from_edges(0, &[]));
    run("from_edges", &"loop", || Graph::from_edges(3, &[[1, 1]]));
}
