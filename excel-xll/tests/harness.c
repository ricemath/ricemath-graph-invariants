/* Given the XLL, when opened and called, then registration and C results agree. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_graphinv.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <winnt.h>

static const struct { const char *symbol; const char *id; const char *help; const char *shape; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "GRAPHINV." #id, help, #shape},
#include "udf_list.h"
#undef UDF
};
static unsigned registered[sizeof rows / sizeof rows[0]];
static unsigned failures, frees;
static int coerce_failure;
static void check(int ok) { if (!ok) { ++failures; } }
static int text_is(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
static const char *registration_type(const char *shape) {
    if (strcmp(shape, "family") == 0) { return "QB$"; }
    if (strcmp(shape, "walk") == 0 || strcmp(shape, "vertex") == 0) { return "QQB$"; }
    if (strcmp(shape, "spectrum") == 0) { return "QQQ$"; }
    return "QQ$";
}
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { check(args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti); if (coerce_failure) { return 1; } *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 11) { ++failures; return 1; }
    check(text_is(args[0], "test") && text_is(args[6], "ricemath graphinv"));
    int found = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (text_is(args[1], rows[i].symbol)) { check(text_is(args[3], rows[i].id) && text_is(args[9], rows[i].help) && text_is(args[2], registration_type(rows[i].shape))); ++registered[i]; found = 1; }
    }
    check(found); result->xltype = xltypeNum; result->val.num = 1.0; return xlretSuccess;
}
static int bits_equal(double left, double right) {
    uint64_t left_bits;
    uint64_t right_bits;
    memcpy(&left_bits, &left, sizeof left_bits); memcpy(&right_bits, &right, sizeof right_bits);
    return left_bits == right_bits;
}
/* The fixed gate builds this harness as one translation unit. */
#include "replay.h"
#include "docs.h"
/* The functions added to the XLL after the first release; each one is checked against tests/data/. */
static const char *const added[] = {
    "acyclic_orientation_count", "center", "chromatic_index", "degree_distance",
    "domination_number", "domination_polynomial", "eccentricity", "edge_cover_number",
    "flow_polynomial", "gutman_index", "hosoya_index", "hyper_wiener_index",
    "independent_domination_number", "is_bipartite", "labeled_bicoloured_graph_count", "labeled_even_graph_count",
    "labeled_forest_count", "labeled_rooted_tree_count", "line_graph", "matching_number",
    "maximum_matching", "odd_girth", "periphery", "proper_colouring_count",
    "reliability_polynomial", "unlabeled_connected_graph_count", "unlabeled_forest_count", "unlabeled_rooted_tree_count",
    "vertex_cover_number"};
static size_t added_slot(const char *name) {
    for (size_t i = 0; i < sizeof added / sizeof added[0]; ++i) { if (strcmp(added[i], name) == 0) { return i; } }
    return SIZE_MAX;
}
static const char *added_shape(const char *name) { return added_slot(name) == SIZE_MAX ? NULL : replay_shape(name); }
#include "data.h"
static unsigned coverage(void) {
    const char *required[] = {
        "characteristic_polynomial", "laplacian_characteristic_polynomial", "signless_laplacian_characteristic_polynomial", "distance_characteristic_polynomial",
        "seidel_characteristic_polynomial", "walk_count", "closed_walk_count", "chromatic_polynomial", "chromatic_number",
        "labeled_graph_count", "connected_labeled_graph_count", "labeled_tree_count", "unlabeled_graph_count", "unlabeled_tree_count",
        "independence_polynomial", "clique_polynomial", "independence_number", "clique_number", "matching_polynomial", "perfect_matching_count",
        "component_count", "diameter", "radius", "wiener_index", "girth", "triangle_count", "adjacency_spectrum", "laplacian_spectrum",
        "signless_laplacian_spectrum", "normalized_laplacian_spectrum", "spanning_tree_count", "tutte_polynomial"};
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        int found = 0;
        for (size_t j = 0; j < sizeof rows / sizeof rows[0]; ++j) { if (strcmp(required[i], rows[j].symbol + 4) == 0) { found = 1; } }
        if (!found) { ++missing; (void)fprintf(stderr, "missing UDF row: rm_graphinv_%s\n", required[i]); }
    }
    for (size_t i = 0; i < sizeof added / sizeof added[0]; ++i) {
        int found = 0;
        for (size_t j = 0; j < sizeof rows / sizeof rows[0]; ++j) { if (strcmp(added[i], rows[j].symbol + 4) == 0) { found = 1; } }
        if (!found) { ++missing; (void)fprintf(stderr, "missing UDF row: rm_graphinv_%s\n", added[i]); }
    }
    return missing;
}
#define EXPECT_charpoly(name) rm_graphinv_poly p; code = rm_graphinv_##name(graph, &p, NULL); words[count++] = p.degree; for (size_t j = 0; j <= p.degree; ++j) { words[count++] = p.coefficients[j].lo; words[count++] = (uint64_t)p.coefficients[j].hi; }
#define EXPECT_small(name) size_t v = 0; code = rm_graphinv_##name(graph, &v, NULL); words[count++] = v;
#define EXPECT_count64(name) uint64_t v = 0; code = rm_graphinv_##name(graph, &v, NULL); words[count++] = v;
#define EXPECT_wide(name) rm_graphinv_u128 v = {0}; code = rm_graphinv_##name(graph, &v, NULL); words[count++] = v.lo; words[count++] = v.hi;
#define EXPECT_flag(name) int32_t v = 0; code = rm_graphinv_##name(graph, &v, NULL); words[count++] = v != 0;
#define EXPECT_mask(name) uint32_t v = 0; code = rm_graphinv_##name(graph, &v, NULL); words[count++] = v;
#define EXPECT_vertex(name) size_t v = 0; code = rm_graphinv_##name(graph, 2, &v, NULL); words[count++] = v;
#define EXPECT_edges(name) size_t v[32] = {0}; size_t m = 0; code = rm_graphinv_##name(graph, v, 16, &m, NULL); words[count++] = m; for (size_t j = 0; j < 2 * m; ++j) { words[count++] = v[j]; }
#define EXPECT_graphout(name) rm_graphinv_graph v; code = rm_graphinv_##name(graph, &v, NULL); words[count++] = v.n; for (size_t j = 0; j < 32; ++j) { words[count++] = v.adjacency[j]; }
#define EXPECT_family(name) rm_graphinv_u128 v = {0}; code = rm_graphinv_##name(3, &v, NULL); words[count++] = v.lo; words[count++] = v.hi;
#define EXPECT_walk(name) rm_graphinv_u128 v = {0}; code = rm_graphinv_##name(graph, 2, &v, NULL); words[count++] = v.lo; words[count++] = v.hi;
#define EXPECT_spectrum(name) double v[32]; code = rm_graphinv_##name(graph, v, 32, &count, NULL); for (size_t j = 0; j < count; ++j) { memcpy(&words[j], &v[j], sizeof(double)); }
#define EXPECT_tutte(name) rm_graphinv_tutte p; code = rm_graphinv_##name(graph, &p, NULL); words[count++] = p.x_degree; words[count++] = p.y_degree; for (size_t j = 0; j <= p.x_degree; ++j) { for (size_t k = 0; k <= p.y_degree; ++k) { words[count++] = p.coefficients[j * 25 + k]; } }
#define UDF(name, id, shape, help) static void test_##name(HMODULE dll, const rm_graphinv_graph *graph) { \
    uint64_t args[34] = {3}; for (size_t j = 0; j < 32; ++j) { args[j + 1] = graph->adjacency[j]; } \
    uint64_t words[627] = {0}; size_t count = 0; int32_t code; EXPECT_##shape(name) check(code == 0); \
    args[33] = strcmp(#shape, "spectrum") == 0 ? 32 : 2; \
    check(replay_value(replay_call(dll, #name, #shape, args, strcmp(#shape, "family") == 0 ? 1 : 34), #shape, words, count, code)); }
#include "udf_list.h"
#undef UDF
static void run_valid(HMODULE dll, const rm_graphinv_graph *graph, void (*test)(HMODULE, const rm_graphinv_graph *), const char *name) {
    unsigned before = failures; test(dll, graph);
    // cppcheck-suppress knownConditionTrueFalse ; the callback raises failures through check()
    if (failures != before) { (void)fprintf(stderr, "valid input differs: %s\n", name); }
}
static void valid_inputs(HMODULE dll) {
    rm_graphinv_graph graph; check(rm_graphinv_graph_cycle(3, &graph, NULL) == 0);
#define UDF(name, id, shape, help) run_valid(dll, &graph, test_##name, #name);
#include "udf_list.h"
#undef UDF
}
static void expect_error(const XLOPER12 *value, int code) { check(value != NULL && value->xltype == xltypeErr && value->val.err == code); }
/* One invalid input for every UDF: a self-loop (graph shapes) or a negative count. */
static void invalid_each(HMODULE dll, XLOPER12 *input, XLOPER12 *cells) {
    union { FARPROC address; XLOPER12 *(*graph)(XLOPER12 *); XLOPER12 *(*family)(double); XLOPER12 *(*walk)(XLOPER12 *, double); } call;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        const char *shape = rows[i].shape; call.address = GetProcAddress(dll, rows[i].symbol); unsigned before = failures;
        if (call.address == NULL) { check(0); continue; }
        cells[0].val.num = 1;
        if (strcmp(shape, "family") == 0) { expect_error(call.family(-1), xlerrNum); }
        else if (strcmp(shape, "walk") == 0 || strcmp(shape, "vertex") == 0) { expect_error(call.walk(input, 0), xlerrNum); }
        else if (strcmp(shape, "spectrum") != 0) { expect_error(call.graph(input), xlerrNum); }
        if (failures != before) { (void)fprintf(stderr, "invalid input not rejected: %s\n", rows[i].symbol); }
    }
}
static void invalid_inputs(HMODULE dll) {
    union { FARPROC address; XLOPER12 *(*graph)(XLOPER12 *); XLOPER12 *(*family)(double); XLOPER12 *(*walk)(XLOPER12 *, double); } call;
    XLOPER12 cells[4] = {{.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 input = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    call.address = GetProcAddress(dll, "xll_characteristic_polynomial"); if (call.address == NULL) { check(0); return; }
    expect_error(call.graph(&input), xlerrNum); input.val.array.columns = 3; expect_error(call.graph(&input), xlerrNum);
    coerce_failure = 1; expect_error(call.graph(&input), xlerrValue); coerce_failure = 0;
    input.val.array.columns = 2; cells[0].val.num = 0;
    call.address = GetProcAddress(dll, "xll_walk_count"); if (call.address == NULL) { check(0); return; }
    expect_error(call.walk(&input, -1), xlerrNum); expect_error(call.walk(&input, 0.5), xlerrNum); expect_error(call.walk(&input, 129), xlerrNum);
    call.address = GetProcAddress(dll, "xll_labeled_graph_count"); if (call.address == NULL) { check(0); return; }
    double nan_value; uint64_t nan_bits = UINT64_C(0x7ff8000000000000); memcpy(&nan_value, &nan_bits, sizeof nan_value);
    expect_error(call.family(-1), xlerrNum); expect_error(call.family(0.5), xlerrNum); expect_error(call.family(nan_value), xlerrNum); expect_error(call.family(0x1p64), xlerrNum);
    invalid_each(dll, &input, cells);
    uint64_t wrong[] = {1}; XLOPER12 scalar = {.val.num = 2, .xltype = xltypeNum};
    check(!replay_value(&scalar, "small", wrong, 1, 0)); check(replay_words("-", wrong, 1, 16) == 0);
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 1; }
    typedef int (*Auto)(void);
    typedef XLOPER12 *(*Info)(const XLOPER12 *);
    union { FARPROC address; Auto function; } opening = {.address = GetProcAddress(dll, "xlAutoOpen")}, closing = {.address = GetProcAddress(dll, "xlAutoClose")};
    union { FARPROC address; Info function; } manager = {.address = GetProcAddress(dll, "xlAddInManagerInfo12")};
    Auto open = opening.function;
    Auto close = closing.function; Info info = manager.function;
    if (open == NULL || close == NULL || info == NULL) { return 1; }
    check(open() == 1);
    failures += coverage();
    failures += docs_check(dll);
    failures += data_check(dll);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(registered[i] == 1); }
    valid_inputs(dll); invalid_inputs(dll);
    failures += replay(dll, argc >= 3 ? argv[2] : "");
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(text_is(info(&action), "ricemath graphinv")); check(close() == 1); check(frees >= 9);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u UDFs checked, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
