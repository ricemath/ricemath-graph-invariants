//! Replays fresh independent oracle values through every computing C export.
use ricemath_graph_invariants_capi::*;

trait Text {
    fn text(&self) -> String;
}
macro_rules! scalar_text { ($($t:ty),*) => { $(impl Text for $t { fn text(&self) -> String { self.to_string() } })* }; }
scalar_text!(usize, u64, u32, i32);
impl Text for RmGraphinvU128 {
    fn text(&self) -> String {
        (u128::from(self.hi) * (1_u128 << 64) + u128::from(self.lo)).to_string()
    }
}
impl Text for RmGraphinvPoly {
    fn text(&self) -> String {
        self.coefficients
            .iter()
            .take(usize::try_from(self.degree).unwrap() + 1)
            .map(|c| (i128::from(c.hi) * (1_i128 << 64) + i128::from(c.lo)).to_string())
            .collect::<Vec<_>>()
            .join(";")
    }
}
impl Text for RmGraphinvGraph {
    fn text(&self) -> String {
        let n = usize::try_from(self.n).unwrap();
        let mut degrees: Vec<_> = self
            .adjacency
            .iter()
            .take(n)
            .map(|a| a.count_ones())
            .collect();
        let size: u32 = degrees.iter().sum::<u32>() / 2;
        degrees.sort_unstable();
        let mut values = vec![self.n.to_string(), size.to_string()];
        values.extend(degrees.iter().map(ToString::to_string));
        values.join(";")
    }
}
impl Text for RmGraphinvTutte {
    fn text(&self) -> String {
        let mut values = vec![self.x_degree.to_string(), self.y_degree.to_string()];
        for a in 0..=self.x_degree {
            for b in 0..=self.y_degree {
                values.push(self.coefficients[usize::try_from(a * 25 + b).unwrap()].to_string());
            }
        }
        values.join(";")
    }
}
fn graph(text: &str) -> RmGraphinvGraph {
    let (n, edges) = text.split_once(':').unwrap_or(("0", ""));
    let edges: Vec<usize> = edges
        .split(',')
        .filter(|e| !e.is_empty() && *e != "-")
        .flat_map(|e| e.split('-').map(|v| v.parse().unwrap()))
        .collect();
    let mut g = RmGraphinvGraph {
        n: 0,
        adjacency: [0; 32],
    };
    // SAFETY: the edge buffer is nonnull even when empty; output is separate and writable.
    assert_eq!(
        unsafe {
            rm_graphinv_graph_from_edges(
                n.parse().unwrap(),
                edges.as_ptr(),
                edges.len() / 2,
                &raw mut g,
                core::ptr::null_mut(),
            )
        },
        0
    );
    g
}
macro_rules! dispatch { ($name:ident, $graph:ident, $integer:ident, $detail:ident) => {{
        match $name {
        // dispatch-begin
        "characteristic_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_characteristic_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "laplacian_characteristic_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_laplacian_characteristic_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "chromatic_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_chromatic_polynomial(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "matching_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_matching_polynomial(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "independence_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_independence_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "clique_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_clique_polynomial(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "tutte_polynomial" => {
            let mut value: RmGraphinvTutte = RmGraphinvTutte {
                x_degree: 0,
                y_degree: 0,
                coefficients: [0; 625],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_tutte_polynomial(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "chromatic_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_chromatic_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "independence_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_independence_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "clique_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_clique_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "component_count" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_component_count(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "diameter" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_diameter(&raw const $graph, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "radius" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_radius(&raw const $graph, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "girth" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_girth(&raw const $graph, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "triangle_count" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_triangle_count(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "wiener_index" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_wiener_index(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "perfect_matching_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_perfect_matching_count(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "spanning_tree_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_spanning_tree_count(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_graph_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_graph_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "connected_labeled_graph_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_connected_labeled_graph_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_tree_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_labeled_tree_count($integer, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "unlabeled_graph_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_graph_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "unlabeled_tree_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_tree_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "signless_laplacian_characteristic_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_signless_laplacian_characteristic_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "distance_characteristic_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_distance_characteristic_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "seidel_characteristic_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_seidel_characteristic_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "line_graph" => {
            let mut value: RmGraphinvGraph = RmGraphinvGraph {
                n: 0,
                adjacency: [0; 32],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_line_graph(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "line_graph_f32" => {
            let mut value: RmGraphinvGraph = RmGraphinvGraph {
                n: 0,
                adjacency: [0; 32],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_line_graph_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "chromatic_index" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_chromatic_index(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "chromatic_index_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_chromatic_index_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "acyclic_orientation_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_acyclic_orientation_count(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "acyclic_orientation_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_acyclic_orientation_count_f32(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "labeled_rooted_tree_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_rooted_tree_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_rooted_tree_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_rooted_tree_count_f32($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_forest_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_forest_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_forest_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_forest_count_f32($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "unlabeled_rooted_tree_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_rooted_tree_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "unlabeled_rooted_tree_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_rooted_tree_count_f32(
                    $integer,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "unlabeled_connected_graph_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_connected_graph_count(
                    $integer,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "unlabeled_connected_graph_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_connected_graph_count_f32(
                    $integer,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "unlabeled_forest_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_forest_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "unlabeled_forest_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_unlabeled_forest_count_f32($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_even_graph_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_even_graph_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_even_graph_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_even_graph_count_f32($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_bicoloured_graph_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_bicoloured_graph_count($integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "labeled_bicoloured_graph_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_labeled_bicoloured_graph_count_f32(
                    $integer,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "domination_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_domination_polynomial(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "domination_polynomial_f32" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_domination_polynomial_f32(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "domination_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_domination_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "domination_number_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_domination_number_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "independent_domination_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_independent_domination_number(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "independent_domination_number_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_independent_domination_number_f32(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "vertex_cover_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_vertex_cover_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "vertex_cover_number_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_vertex_cover_number_f32(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "matching_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_matching_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "matching_number_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_matching_number_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "hosoya_index" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_hosoya_index(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "hosoya_index_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_hosoya_index_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "edge_cover_number" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_edge_cover_number(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "edge_cover_number_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_edge_cover_number_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "center" => {
            let mut value: u32 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_center(&raw const $graph, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "center_f32" => {
            let mut value: u32 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_center_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "periphery" => {
            let mut value: u32 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_periphery(&raw const $graph, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "periphery_f32" => {
            let mut value: u32 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_periphery_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "is_bipartite" => {
            let mut value: i32 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_is_bipartite(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "is_bipartite_f32" => {
            let mut value: i32 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_is_bipartite_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "odd_girth" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code =
                unsafe { rm_graphinv_odd_girth(&raw const $graph, &raw mut value, &raw mut $detail) };
            (code, value.text())
        }
        "odd_girth_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_odd_girth_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "hyper_wiener_index" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_hyper_wiener_index(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "hyper_wiener_index_f32" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_hyper_wiener_index_f32(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "degree_distance" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_degree_distance(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "degree_distance_f32" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_degree_distance_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "gutman_index" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_gutman_index(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "gutman_index_f32" => {
            let mut value: u64 = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_gutman_index_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "flow_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_flow_polynomial(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "flow_polynomial_f32" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_flow_polynomial_f32(&raw const $graph, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "reliability_polynomial" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_reliability_polynomial(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "reliability_polynomial_f32" => {
            let mut value: RmGraphinvPoly = RmGraphinvPoly {
                degree: 0,
                coefficients: [RmGraphinvI128 { lo: 0, hi: 0 }; 33],
            };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_reliability_polynomial_f32(
                    &raw const $graph,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "eccentricity" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_eccentricity(&raw const $graph, $integer, &raw mut value, &raw mut $detail)
            };
            (code, value.text())
        }
        "eccentricity_f32" => {
            let mut value: usize = 0;
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_eccentricity_f32(
                    &raw const $graph,
                    $integer,
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "proper_colouring_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_proper_colouring_count(
                    &raw const $graph,
                    u32::try_from($integer).unwrap(),
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "proper_colouring_count_f32" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_proper_colouring_count_f32(
                    &raw const $graph,
                    u32::try_from($integer).unwrap(),
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "walk_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_walk_count(
                    &raw const $graph,
                    u32::try_from($integer).unwrap(),
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        "closed_walk_count" => {
            let mut value: RmGraphinvU128 = RmGraphinvU128 { lo: 0, hi: 0 };
            // SAFETY: $graph, output and $detail are separate live objects of the declared types.
            let code = unsafe {
                rm_graphinv_closed_walk_count(
                    &raw const $graph,
                    u32::try_from($integer).unwrap(),
                    &raw mut value,
                    &raw mut $detail,
                )
            };
            (code, value.text())
        }
        // dispatch-end
        "maximum_matching" | "maximum_matching_f32" => {
            let export = if $name.ends_with("_f32") {
                rm_graphinv_maximum_matching_f32
            } else {
                rm_graphinv_maximum_matching
            };
            let mut pairs = [0_usize; 32];
            let mut count = 0;
            // SAFETY: pairs holds 16 pairs; all output pointers are separate live objects.
            let code = unsafe {
                export(
                    &raw const $graph,
                    pairs.as_mut_ptr(),
                    16,
                    &raw mut count,
                    &raw mut $detail,
                )
            };
            let mut used = 0_u32;
            for pair in pairs.chunks_exact(2).take(count) {
                let (u, v) = (pair[0], pair[1]);
                assert!(
                    u < usize::try_from($graph.n).unwrap()
                        && v < usize::try_from($graph.n).unwrap()
                        && u != v
                );
                let bits = (1_u32 << u) | (1_u32 << v);
                assert_eq!(used & bits, 0);
                used |= bits;
                assert_ne!($graph.adjacency[u] & (1 << v), 0);
            }
            (code, count.to_string())
        }
        _ => panic!("no C dispatch for {}", $name),
        }
    }};
}

fn exact(
    name: &str,
    graph: RmGraphinvGraph,
    integer: usize,
) -> (i32, String, RmGraphinvErrorDetail) {
    let mut detail = RmGraphinvErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    let (code, text) = dispatch!(name, graph, integer, detail);
    (code, text, detail)
}
fn check_error(row: &[&str], code: i32, detail: &RmGraphinvErrorDetail) {
    assert_eq!(code, detail.code);
    match row[4] {
        "-" => assert_eq!(code, 0, "{} {}", row[0], row[1]),
        "NoValue" => assert_eq!(rm_graphinv_error_kind(code), 2, "{} {}", row[0], row[1]),
        expected => {
            assert_eq!(rm_graphinv_error_kind(code), 1, "{} {}", row[0], row[1]);
            let field: String = detail
                .field
                .iter()
                .take_while(|v| **v != 0)
                .map(|v| char::from(u8::try_from(*v).unwrap()))
                .collect();
            assert_eq!(expected.strip_prefix("InvalidInput:").unwrap(), field);
        }
    }
}
macro_rules! spectrum {
    ($row:ident, $graph:ident, $ty:ty, $k:expr, $($name:literal => $f:path),*) => {{
        let export = match $row[0] { $($name => $f,)* name => panic!("no C spectrum dispatch for {name}") };
        let mut out: [$ty;32] = [0.0;32]; let mut count = 0;
        let mut detail = RmGraphinvErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0;32], reason: [0;128] };
        // SAFETY: out has the requested length (at most 32); graph, count and detail are separate.
        let code = unsafe { export(&raw const $graph, out.as_mut_ptr(), if $row[3] == "-" { usize::try_from($graph.n).unwrap() } else { $row[3].parse().unwrap() }, &raw mut count, &raw mut detail) };
        check_error(&$row, code, &detail);
        if code == 0 {
            let want: Vec<f64> = $row[5].split(';').map(|s| s.parse().unwrap()).collect();
            let scale = want.iter().fold(1.0_f64, |a,b| a.max(b.abs()));
            let bound = $row[$k].parse::<f64>().unwrap() * f64::from(<$ty>::EPSILON) * scale;
            assert_eq!(count,want.len());
            for (a,b) in out.iter().take(count).zip(want) { assert!((f64::from(*a)-b).abs() <= bound, "{} {}",$row[0],$row[1]); }
        }
    }};
}
#[test]
fn fresh_replay() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    if !root.join("tests/sverif/generated").is_dir() {
        println!("SKIP fresh C replay: tests/sverif/generated absent");
        return;
    }
    let text =
        std::fs::read_to_string(root.join("tests/sverif/generated/fresh_points.tsv")).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t") && !l.is_empty())
    {
        let row: Vec<_> = line.split('\t').collect();
        assert_eq!(row.len(), 10);
        let g = graph(row[2]);
        if row[0].ends_with("_spectrum") {
            spectrum!(row,g,f64,7,"adjacency_spectrum" => rm_graphinv_adjacency_spectrum, "laplacian_spectrum" => rm_graphinv_laplacian_spectrum,"signless_laplacian_spectrum" => rm_graphinv_signless_laplacian_spectrum,"normalized_laplacian_spectrum" => rm_graphinv_normalized_laplacian_spectrum);
            spectrum!(row,g,f32,8,"adjacency_spectrum" => rm_graphinv_adjacency_spectrum_f32, "laplacian_spectrum" => rm_graphinv_laplacian_spectrum_f32,"signless_laplacian_spectrum" => rm_graphinv_signless_laplacian_spectrum_f32,"normalized_laplacian_spectrum" => rm_graphinv_normalized_laplacian_spectrum_f32);
        } else {
            let integer = if row[3] == "-" {
                0
            } else {
                row[3].parse().unwrap()
            };
            let (code, value, detail) = exact(row[0], g, integer);
            check_error(&row, code, &detail);
            if code == 0 {
                assert_eq!(value, row[5].replace(',', ";"), "{} {}", row[0], row[1]);
            }
        }
        seen.insert(row[0]);
        count += 1;
    }
    assert_eq!(seen.len(), 61);
    assert!(count > 0);
    println!("C fresh replay: {count} rows, {} functions", seen.len());
}
