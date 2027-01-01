/* C99 ABI checks: layouts, every export, exact values, spectra, and errors. */
#include "ricemath_graphinv.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static unsigned checks;
static int status;
static void check(int passed, const char *name) {
    ++checks;
    if (!passed) { printf("FAIL: %s\n", name); status = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define OK(call) CHECK((call) == 0)
#define OFFSET(type, field, value) CHECK(offsetof(type, field) == (value))
static void layouts(void) {
    CHECK(sizeof(rm_ratio) == 16); OFFSET(rm_ratio, num, 0); OFFSET(rm_ratio, den, 8);
    CHECK(sizeof(rm_graphinv_graph) == 132); OFFSET(rm_graphinv_graph, n, 0);
    OFFSET(rm_graphinv_graph, adjacency, 4);
    CHECK(sizeof(rm_graphinv_i128) == 16); OFFSET(rm_graphinv_i128, lo, 0);
    OFFSET(rm_graphinv_i128, hi, 8);
    CHECK(sizeof(rm_graphinv_u128) == 16); OFFSET(rm_graphinv_u128, lo, 0);
    OFFSET(rm_graphinv_u128, hi, 8);
    CHECK(sizeof(rm_graphinv_poly) == 536); OFFSET(rm_graphinv_poly, degree, 0);
    OFFSET(rm_graphinv_poly, coefficients, 8);
    CHECK(sizeof(rm_graphinv_tutte) == 5008); OFFSET(rm_graphinv_tutte, x_degree, 0);
    OFFSET(rm_graphinv_tutte, y_degree, 4); OFFSET(rm_graphinv_tutte, coefficients, 8);
    CHECK(sizeof(rm_graphinv_error_detail) == 208);
    OFFSET(rm_graphinv_error_detail, code, 0); OFFSET(rm_graphinv_error_detail, set, 4);
    OFFSET(rm_graphinv_error_detail, expected, 8); OFFSET(rm_graphinv_error_detail, found, 16);
    OFFSET(rm_graphinv_error_detail, index, 24);
    OFFSET(rm_graphinv_error_detail, expected_value, 32);
    OFFSET(rm_graphinv_error_detail, found_value, 40);
    OFFSET(rm_graphinv_error_detail, field, 48); OFFSET(rm_graphinv_error_detail, reason, 80);
}
static void constructors(rm_graphinv_graph *g) {
    rm_graphinv_graph path = {0};
    const size_t edges[] = {0, 1, 1, 2};
    OK(rm_graphinv_graph_from_edges(3, edges, 2, g, NULL));
    OK(rm_graphinv_graph_path(3, &path, NULL)); CHECK(memcmp(g, &path, sizeof(path)) == 0);
    OK(rm_graphinv_graph_empty(3, g, NULL)); OK(rm_graphinv_graph_star(4, g, NULL));
    OK(rm_graphinv_graph_wheel(5, g, NULL)); OK(rm_graphinv_graph_hypercube(3, g, NULL));
    OK(rm_graphinv_graph_complete_bipartite(2, 3, g, NULL));
    OK(rm_graphinv_graph_grid(2, 3, g, NULL));
    OK(rm_graphinv_graph_petersen(g, NULL)); CHECK(g->n == 10);
}
static void exact(const rm_graphinv_graph *g) {
    rm_graphinv_poly p = {0}; rm_graphinv_tutte t = {0}; rm_graphinv_u128 u = {0};
    rm_graphinv_graph small = {0}; size_t n = 0; uint64_t w = 0;
    OK(rm_graphinv_spanning_tree_count(g, &u, NULL)); CHECK(u.lo == 2000 && u.hi == 0);
    OK(rm_graphinv_chromatic_number(g, &n, NULL)); CHECK(n == 3);
    OK(rm_graphinv_girth(g, &n, NULL)); CHECK(n == 5);
    OK(rm_graphinv_diameter(g, &n, NULL)); CHECK(n == 2);
    OK(rm_graphinv_triangle_count(g, &w, NULL)); CHECK(w == 0);
    OK(rm_graphinv_independence_number(g, &n, NULL)); CHECK(n == 4);
    OK(rm_graphinv_clique_number(g, &n, NULL)); OK(rm_graphinv_component_count(g, &n, NULL));
    OK(rm_graphinv_radius(g, &n, NULL)); OK(rm_graphinv_wiener_index(g, &w, NULL));
    OK(rm_graphinv_characteristic_polynomial(g, &p, NULL));
    OK(rm_graphinv_laplacian_characteristic_polynomial(g, &p, NULL));
    OK(rm_graphinv_chromatic_polynomial(g, &p, NULL));
    OK(rm_graphinv_matching_polynomial(g, &p, NULL));
    OK(rm_graphinv_independence_polynomial(g, &p, NULL));
    OK(rm_graphinv_clique_polynomial(g, &p, NULL)); OK(rm_graphinv_tutte_polynomial(g, &t, NULL));
    OK(rm_graphinv_perfect_matching_count(g, &u, NULL));
    OK(rm_graphinv_graph_complete(4, &small, NULL));
    OK(rm_graphinv_perfect_matching_count(&small, &u, NULL)); CHECK(u.lo == 3 && u.hi == 0);
    OK(rm_graphinv_labeled_tree_count(5, &u, NULL)); CHECK(u.lo == 125 && u.hi == 0);
    OK(rm_graphinv_labeled_graph_count(5, &u, NULL));
    OK(rm_graphinv_connected_labeled_graph_count(5, &u, NULL));
    OK(rm_graphinv_unlabeled_graph_count(5, &u, NULL));
    OK(rm_graphinv_unlabeled_tree_count(5, &u, NULL));
    OK(rm_graphinv_graph_complete(3, &small, NULL));
    OK(rm_graphinv_chromatic_polynomial(&small, &p, NULL)); CHECK(p.degree == 3);
    CHECK(p.coefficients[0].lo == 0 && p.coefficients[0].hi == 0);
    CHECK(p.coefficients[1].lo == 2 && p.coefficients[1].hi == 0);
    CHECK(p.coefficients[2].lo == UINT64_MAX - 2 && p.coefficients[2].hi == -1);
    CHECK(p.coefficients[3].lo == 1 && p.coefficients[3].hi == 0);
    OK(rm_graphinv_graph_cycle(3, &small, NULL));
    OK(rm_graphinv_tutte_polynomial(&small, &t, NULL));
    for (size_t i = 0; i < 625; ++i) { CHECK(t.coefficients[i] == (uint64_t)(i == 1 || i == 25 || i == 50)); }
}
static void more_charpoly(void) {
    rm_graphinv_graph g = {0}; rm_graphinv_poly p = {0}; rm_graphinv_u128 u = {0};
    rm_graphinv_error_detail d;
    OK(rm_graphinv_graph_path(2, &g, NULL));
    OK(rm_graphinv_signless_laplacian_characteristic_polynomial(&g, &p, &d));
    CHECK(p.degree == 2 && p.coefficients[1].lo == UINT64_MAX - 1 && p.coefficients[1].hi == -1);
    OK(rm_graphinv_distance_characteristic_polynomial(&g, &p, &d));
    CHECK(p.degree == 2 && p.coefficients[0].lo == UINT64_MAX && p.coefficients[0].hi == -1);
    OK(rm_graphinv_seidel_characteristic_polynomial(&g, &p, &d));
    CHECK(p.degree == 2 && p.coefficients[0].lo == UINT64_MAX && p.coefficients[0].hi == -1);
    OK(rm_graphinv_walk_count(&g, 128, &u, &d)); CHECK(u.lo == 2 && u.hi == 0 && d.code == 0);
    OK(rm_graphinv_closed_walk_count(&g, 128, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_walk_count(&g, 129, &u, &d) == 513);
    CHECK(d.code == 513 && strcmp(d.field, "k") == 0 && u.lo == 2);
    CHECK(rm_graphinv_closed_walk_count(NULL, 0, &u, &d) == 259);
    CHECK(rm_graphinv_walk_count(&g, 0, NULL, &d) == 771);
    CHECK(rm_graphinv_closed_walk_count(&g, 0, NULL, &d) == 771);
    OK(rm_graphinv_graph_empty(2, &g, NULL));
    CHECK(rm_graphinv_distance_characteristic_polynomial(&g, &p, &d) == 2);
}
static void chromatic_families(void) {
    rm_graphinv_graph g = {0}; rm_graphinv_graph line = {0}; rm_graphinv_u128 u = {0}; size_t n = 0;
    rm_graphinv_error_detail d;
    OK(rm_graphinv_graph_path(3, &g, NULL));
    OK(rm_graphinv_line_graph(&g, &line, &d)); CHECK(line.n == 2 && line.adjacency[0] == 2 && line.adjacency[1] == 1);
    CHECK(rm_graphinv_line_graph(&g, NULL, &d) == 515);
    OK(rm_graphinv_chromatic_index(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_chromatic_index(&g, NULL, &d) == 515);
    OK(rm_graphinv_acyclic_orientation_count(&g, &u, &d)); CHECK(u.lo == 4 && u.hi == 0);
    CHECK(rm_graphinv_acyclic_orientation_count(&g, NULL, &d) == 515);
    OK(rm_graphinv_proper_colouring_count(&g, 3, &u, &d)); CHECK(u.lo == 12 && u.hi == 0);
    CHECK(rm_graphinv_proper_colouring_count(&g, 3, NULL, &d) == 771);
    OK(rm_graphinv_labeled_rooted_tree_count(3, &u, &d)); CHECK(u.lo == 9 && u.hi == 0);
    CHECK(rm_graphinv_labeled_rooted_tree_count(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_labeled_forest_count(3, &u, &d)); CHECK(u.lo == 7 && u.hi == 0);
    CHECK(rm_graphinv_labeled_forest_count(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_unlabeled_rooted_tree_count(3, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_unlabeled_rooted_tree_count(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_unlabeled_connected_graph_count(3, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_unlabeled_connected_graph_count(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_unlabeled_forest_count(3, &u, &d)); CHECK(u.lo == 3 && u.hi == 0);
    CHECK(rm_graphinv_unlabeled_forest_count(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_labeled_even_graph_count(3, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_labeled_even_graph_count(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_line_graph_f32(&g, &line, &d)); CHECK(line.n == 2 && line.adjacency[0] == 2 && line.adjacency[1] == 1);
    CHECK(rm_graphinv_line_graph_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_chromatic_index_f32(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_chromatic_index_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_acyclic_orientation_count_f32(&g, &u, &d)); CHECK(u.lo == 4 && u.hi == 0);
    CHECK(rm_graphinv_acyclic_orientation_count_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_proper_colouring_count_f32(&g, 3, &u, &d)); CHECK(u.lo == 12 && u.hi == 0);
    CHECK(rm_graphinv_proper_colouring_count_f32(&g, 3, NULL, &d) == 771);
    OK(rm_graphinv_labeled_rooted_tree_count_f32(3, &u, &d)); CHECK(u.lo == 9 && u.hi == 0);
    CHECK(rm_graphinv_labeled_rooted_tree_count_f32(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_labeled_forest_count_f32(3, &u, &d)); CHECK(u.lo == 7 && u.hi == 0);
    CHECK(rm_graphinv_labeled_forest_count_f32(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_unlabeled_rooted_tree_count_f32(3, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_unlabeled_rooted_tree_count_f32(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_unlabeled_connected_graph_count_f32(3, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_unlabeled_connected_graph_count_f32(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_unlabeled_forest_count_f32(3, &u, &d)); CHECK(u.lo == 3 && u.hi == 0);
    CHECK(rm_graphinv_unlabeled_forest_count_f32(SIZE_MAX, &u, &d) == 257);
    OK(rm_graphinv_labeled_even_graph_count_f32(3, &u, &d)); CHECK(u.lo == 2 && u.hi == 0);
    CHECK(rm_graphinv_labeled_even_graph_count_f32(SIZE_MAX, &u, &d) == 257);
}
/* Given P4, both ABI names preserve exact results and reject invalid outputs. */
static void independence_matching_metric(void) {
    rm_graphinv_graph g = {0}; rm_graphinv_poly p = {0}; rm_graphinv_u128 u = {0};
    size_t n = 99; size_t pairs[4] = {99, 99, 99, 99}; rm_graphinv_error_detail d;
    OK(rm_graphinv_graph_path(4, &g, NULL));
    OK(rm_graphinv_domination_number(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_domination_number(&g, NULL, &d) == 515);
    OK(rm_graphinv_independent_domination_number(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_independent_domination_number(&g, NULL, &d) == 515);
    OK(rm_graphinv_vertex_cover_number(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_vertex_cover_number(&g, NULL, &d) == 515);
    OK(rm_graphinv_matching_number(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_matching_number(&g, NULL, &d) == 515);
    OK(rm_graphinv_edge_cover_number(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_edge_cover_number(&g, NULL, &d) == 515);
    OK(rm_graphinv_labeled_bicoloured_graph_count(3, &u, &d)); CHECK(u.lo == 26 && u.hi == 0);
    CHECK(rm_graphinv_labeled_bicoloured_graph_count(21, &u, &d) == 257);
    OK(rm_graphinv_domination_polynomial(&g, &p, &d)); CHECK(p.degree == 4 && p.coefficients[2].lo == 4);
    CHECK(rm_graphinv_domination_polynomial(&g, NULL, &d) == 515);
    OK(rm_graphinv_hosoya_index(&g, &u, &d)); CHECK(u.lo == 5 && u.hi == 0);
    CHECK(rm_graphinv_hosoya_index(&g, NULL, &d) == 515);
    OK(rm_graphinv_eccentricity(&g, 0, &n, &d)); CHECK(n == 3);
    CHECK(rm_graphinv_eccentricity(&g, 4, &n, &d) == 513);
    OK(rm_graphinv_maximum_matching(&g, pairs, 2, &n, &d)); CHECK(n == 2 && pairs[0] == 0 && pairs[1] == 1 && pairs[2] == 2 && pairs[3] == 3);
    CHECK(rm_graphinv_maximum_matching(&g, pairs, 1, &n, &d) == 513);
    OK(rm_graphinv_domination_number_f32(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_domination_number_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_independent_domination_number_f32(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_independent_domination_number_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_vertex_cover_number_f32(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_vertex_cover_number_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_matching_number_f32(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_matching_number_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_edge_cover_number_f32(&g, &n, &d)); CHECK(n == 2);
    CHECK(rm_graphinv_edge_cover_number_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_labeled_bicoloured_graph_count_f32(3, &u, &d)); CHECK(u.lo == 26 && u.hi == 0);
    CHECK(rm_graphinv_labeled_bicoloured_graph_count_f32(21, &u, &d) == 257);
    OK(rm_graphinv_domination_polynomial_f32(&g, &p, &d)); CHECK(p.degree == 4 && p.coefficients[2].lo == 4);
    CHECK(rm_graphinv_domination_polynomial_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_hosoya_index_f32(&g, &u, &d)); CHECK(u.lo == 5 && u.hi == 0);
    CHECK(rm_graphinv_hosoya_index_f32(&g, NULL, &d) == 515);
    OK(rm_graphinv_eccentricity_f32(&g, 0, &n, &d)); CHECK(n == 3);
    CHECK(rm_graphinv_eccentricity_f32(&g, 4, &n, &d) == 513);
    OK(rm_graphinv_maximum_matching_f32(&g, pairs, 2, &n, &d)); CHECK(n == 2 && pairs[0] == 0 && pairs[1] == 1 && pairs[2] == 2 && pairs[3] == 3);
    CHECK(rm_graphinv_maximum_matching_f32(&g, pairs, 1, &n, &d) == 513);
}
/* Given P4 and C5, both ABI names preserve exact metric and polynomial values. */
static void metric_tutte(void) {
    rm_graphinv_graph path = {0}; rm_graphinv_graph cycle = {0};
    rm_graphinv_poly p = {0}; uint32_t bits = 0; int32_t flag = -1;
    size_t n = 0; uint64_t w = 0; rm_graphinv_error_detail d;
    OK(rm_graphinv_graph_path(4, &path, NULL));
    OK(rm_graphinv_graph_cycle(5, &cycle, NULL));
    OK(rm_graphinv_center(&path, &bits, &d)); CHECK(bits == 6);
    CHECK(rm_graphinv_center(&path, NULL, &d) == 515);
    OK(rm_graphinv_periphery(&path, &bits, &d)); CHECK(bits == 9);
    CHECK(rm_graphinv_periphery(&path, NULL, &d) == 515);
    OK(rm_graphinv_is_bipartite(&path, &flag, &d)); CHECK(flag == 1);
    CHECK(rm_graphinv_is_bipartite(&path, NULL, &d) == 515);
    OK(rm_graphinv_odd_girth(&cycle, &n, &d)); CHECK(n == 5);
    CHECK(rm_graphinv_odd_girth(&cycle, NULL, &d) == 515);
    OK(rm_graphinv_hyper_wiener_index(&path, &w, &d)); CHECK(w == 15);
    CHECK(rm_graphinv_hyper_wiener_index(&path, NULL, &d) == 515);
    OK(rm_graphinv_degree_distance(&path, &w, &d)); CHECK(w == 28);
    CHECK(rm_graphinv_degree_distance(&path, NULL, &d) == 515);
    OK(rm_graphinv_gutman_index(&path, &w, &d)); CHECK(w == 19);
    CHECK(rm_graphinv_gutman_index(&path, NULL, &d) == 515);
    OK(rm_graphinv_flow_polynomial(&cycle, &p, &d)); CHECK(p.degree == 1 && p.coefficients[0].lo == UINT64_MAX && p.coefficients[0].hi == -1 && p.coefficients[1].lo == 1 && p.coefficients[1].hi == 0);
    CHECK(rm_graphinv_flow_polynomial(&cycle, NULL, &d) == 515);
    OK(rm_graphinv_reliability_polynomial(&path, &p, &d)); CHECK(p.degree == 3 && p.coefficients[3].lo == 1 && p.coefficients[3].hi == 0);
    CHECK(rm_graphinv_reliability_polynomial(&path, NULL, &d) == 515);
    OK(rm_graphinv_is_bipartite(&cycle, &flag, &d)); CHECK(flag == 0);
    OK(rm_graphinv_center_f32(&path, &bits, &d)); CHECK(bits == 6);
    CHECK(rm_graphinv_center_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_periphery_f32(&path, &bits, &d)); CHECK(bits == 9);
    CHECK(rm_graphinv_periphery_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_is_bipartite_f32(&path, &flag, &d)); CHECK(flag == 1);
    CHECK(rm_graphinv_is_bipartite_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_odd_girth_f32(&cycle, &n, &d)); CHECK(n == 5);
    CHECK(rm_graphinv_odd_girth_f32(&cycle, NULL, &d) == 515);
    OK(rm_graphinv_hyper_wiener_index_f32(&path, &w, &d)); CHECK(w == 15);
    CHECK(rm_graphinv_hyper_wiener_index_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_degree_distance_f32(&path, &w, &d)); CHECK(w == 28);
    CHECK(rm_graphinv_degree_distance_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_gutman_index_f32(&path, &w, &d)); CHECK(w == 19);
    CHECK(rm_graphinv_gutman_index_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_flow_polynomial_f32(&cycle, &p, &d)); CHECK(p.degree == 1 && p.coefficients[0].lo == UINT64_MAX && p.coefficients[0].hi == -1 && p.coefficients[1].lo == 1 && p.coefficients[1].hi == 0);
    CHECK(rm_graphinv_flow_polynomial_f32(&cycle, NULL, &d) == 515);
    OK(rm_graphinv_reliability_polynomial_f32(&path, &p, &d)); CHECK(p.degree == 3 && p.coefficients[3].lo == 1 && p.coefficients[3].hi == 0);
    CHECK(rm_graphinv_reliability_polynomial_f32(&path, NULL, &d) == 515);
    OK(rm_graphinv_is_bipartite_f32(&cycle, &flag, &d)); CHECK(flag == 0);
}
static void spectra(const rm_graphinv_graph *g) {
    double out[32] = {0}; float narrow[32] = {0}; size_t count = 0;
    OK(rm_graphinv_adjacency_spectrum(g, out, 32, &count, NULL)); CHECK(count == 10);
    OK(rm_graphinv_adjacency_spectrum_f32(g, narrow, 32, &count, NULL)); CHECK(count == 10);
    for (size_t i = 0; i < 10; ++i) {
        double expected = 3.0;
        if (i < 4) { expected = -2.0; }
        else if (i < 9) { expected = 1.0; }
        CHECK(fabs(out[i] - expected) <= 1e-12);
        CHECK(fabs((double)narrow[i] - expected) <= 1e-5);
    }
    OK(rm_graphinv_laplacian_spectrum(g, out, 32, &count, NULL));
    OK(rm_graphinv_laplacian_spectrum_f32(g, narrow, 32, &count, NULL));
    OK(rm_graphinv_signless_laplacian_spectrum(g, out, 32, &count, NULL));
    OK(rm_graphinv_signless_laplacian_spectrum_f32(g, narrow, 32, &count, NULL));
    OK(rm_graphinv_normalized_laplacian_spectrum(g, out, 32, &count, NULL));
    OK(rm_graphinv_normalized_laplacian_spectrum_f32(g, narrow, 32, &count, NULL));
}
static void errors(rm_graphinv_graph *g) {
    size_t out = 99; rm_graphinv_u128 u = {0}; double values[32] = {17.0}; size_t count = 99;
    const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error"};
    g->n = 33; CHECK(rm_graphinv_diameter(g, &out, NULL) == 257); CHECK(out == 99);
    OK(rm_graphinv_graph_empty(0, g, NULL));
    CHECK(rm_graphinv_diameter(g, &out, NULL) == 2); CHECK(out == 99);
    CHECK(rm_graphinv_labeled_graph_count(17, &u, NULL) == 257);
    OK(rm_graphinv_graph_petersen(g, NULL));
    CHECK(rm_graphinv_adjacency_spectrum(g, values, 3, &count, NULL) == 513);
    CHECK(count == 99 && fabs(values[0] - 17.0) < 1e-12);
    CHECK(rm_graphinv_diameter(g, NULL, NULL) == 515); CHECK(rm_graphinv_error_kind(513) == 1);
    for (int32_t i = 0; i <= 5; ++i) { CHECK(strcmp(rm_graphinv_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_graphinv_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_graphinv_version()) > 0);
}
static void error_details(void) {
    rm_graphinv_error_detail detail;
    rm_graphinv_graph g = {0}; double values[10] = {0}; size_t count = 0;
    const unsigned char *bytes = (const unsigned char *)&detail;
    memset(&detail, 0xff, sizeof(detail));
    CHECK(rm_graphinv_graph_cycle(2, &g, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0);
    CHECK(strcmp(detail.field, "n") == 0 && detail.reason[0] != '\0');
    OK(rm_graphinv_graph_petersen(&g, NULL));
    CHECK(rm_graphinv_adjacency_spectrum(&g, values, 3, &count, &detail) == 513);
    CHECK(detail.code == 513 && detail.set == 0);
    CHECK(strcmp(detail.field, "out") == 0 && detail.reason[0] != '\0');
    OK(rm_graphinv_adjacency_spectrum(&g, values, 10, &count, &detail));
    for (size_t i = 0; i < sizeof(detail); ++i) { CHECK(bytes[i] == 0); }
}
int main(void) {
    rm_graphinv_graph g = {0};
    layouts(); constructors(&g); exact(&g); more_charpoly(); chromatic_families(); independence_matching_metric(); metric_tutte(); spectra(&g); errors(&g); error_details();
    printf("%u checks\n", checks);
    return status;
}
