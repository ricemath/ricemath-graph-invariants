/* Petersen graph through the C API; checked output in docs/c-api.md. */
#include "ricemath_graphinv.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
static void require_ok(int32_t code) {
    if (code != RM_GRAPHINV_OK) { exit(EXIT_FAILURE); }
}
int main(void) {
    rm_graphinv_graph g = {0}; rm_graphinv_u128 u = {0};
    rm_graphinv_poly p = {0}; rm_graphinv_tutte t = {0};
    rm_graphinv_error_detail detail;
    size_t edges[30] = {0}; size_t count = 0; size_t number = 0;
    double wide[10] = {0}; float narrow[10] = {0}; uint64_t trees = 0;
    int32_t code;
    for (size_t i = 0; i < 5; ++i) {
        edges[6 * i] = i; edges[6 * i + 1] = (i + 1) % 5;
        edges[6 * i + 2] = i; edges[6 * i + 3] = i + 5;
        edges[6 * i + 4] = i + 5; edges[6 * i + 5] = 5 + (i + 2) % 5;
    }
    require_ok(rm_graphinv_graph_from_edges(10, edges, 15, &g, NULL));
    require_ok(rm_graphinv_spanning_tree_count(&g, &u, NULL));
    if (u.hi != 0) { return 1; }
    printf("spanning_tree_count: %" PRIu64 "\n", u.lo);
    require_ok(rm_graphinv_chromatic_number(&g, &number, NULL));
    printf("chromatic_number: %zu\n", number);
    require_ok(rm_graphinv_chromatic_polynomial(&g, &p, NULL));
    printf("chromatic_polynomial:");
    for (size_t i = 0; i <= p.degree; ++i) {
        if (p.coefficients[i].hi != 0 && p.coefficients[i].hi != -1) { return 1; }
        printf(" %" PRId64, (int64_t)p.coefficients[i].lo);
    }
    printf("\n");
    require_ok(rm_graphinv_tutte_polynomial(&g, &t, NULL));
    for (size_t i = 0; i <= t.x_degree; ++i) {
        for (size_t j = 0; j <= t.y_degree; ++j) { trees += t.coefficients[i * 25 + j]; }
    }
    printf("tutte_polynomial(1,1): %" PRIu64 "\n", trees);
    require_ok(rm_graphinv_adjacency_spectrum(&g, wide, 10, &count, NULL));
    printf("adjacency_spectrum:");
    for (size_t i = 0; i < count; ++i) { printf(" %.15g", wide[i]); }
    printf("\n");
    require_ok(rm_graphinv_adjacency_spectrum_f32(&g, narrow, 10, &count, NULL));
    printf("adjacency_spectrum_f32:");
    for (size_t i = 0; i < count; ++i) { printf(" %.6g", (double)narrow[i]); }
    printf("\n");
    require_ok(rm_graphinv_labeled_tree_count(10, &u, NULL));
    if (u.hi != 0) { return 1; }
    printf("labeled_tree_count(10): %" PRIu64 "\n", u.lo);
    require_ok(rm_graphinv_graph_empty(0, &g, NULL));
    code = rm_graphinv_diameter(&g, &number, &detail);
    printf("diameter(empty): %" PRId32 " %" PRId32 " %s %s\n", code,
           rm_graphinv_error_kind(code), rm_graphinv_error_kind_name(code), detail.reason);
    return 0;
}
