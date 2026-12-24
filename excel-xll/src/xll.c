/* Native Excel bridge; graph arguments are square 0/1 adjacency ranges. */
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_graphinv.h"
#include <string.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 coefficients[1024];
static _Thread_local XCHAR strings[11][256];
static int excel(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? -1 : callback(fn, count, args, out);
}
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static XLOPER12 text(const char *source, size_t slot) {
    XLOPER12 value = {.xltype = xltypeStr};
    size_t length = strlen(source);
    if (length > 255) { length = 255; }
    strings[slot][0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { strings[slot][i + 1] = (XCHAR)(unsigned char)source[i]; }
    value.val.str = strings[slot]; return value;
}
static int graph_input(XLOPER12 *input, rm_graphinv_graph *graph) {
    XLOPER12 converted = {0};
    XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel(xlCoerce, &converted, 2, args) != xlretSuccess) { return xlerrValue; }
    int status = xlerrNum;
    int32_t n = converted.val.array.rows;
    if ((converted.xltype & 0x0fffU) == xltypeMulti && n >= 0 && n <= RM_GRAPHINV_MAX_VERTICES &&
        converted.val.array.columns == n && converted.val.array.lparray != NULL) {
        memset(graph, 0, sizeof *graph); graph->n = (uint32_t)n; status = 0;
        for (int32_t row = 0; row < n; ++row) {
            for (int32_t col = 0; col < n; ++col) {
                const XLOPER12 *cell = &converted.val.array.lparray[(size_t)row * (size_t)n + (size_t)col];
                if (cell->xltype != xltypeNum || (cell->val.num != 0.0 && cell->val.num != 1.0)) { status = xlerrNum; }
                else if (cell->val.num == 1.0) { graph->adjacency[row] |= UINT32_C(1) << (uint32_t)col; }
            }
        }
    }
    XLOPER12 *release[] = {&converted}; (void)excel(xlFree, NULL, 1, release); return status;
}
static double integer(rm_graphinv_i128 value) {
    uint64_t low = value.lo;
    uint64_t high = (uint64_t)value.hi;
    if (value.hi < 0) { low = ~low + UINT64_C(1); high = ~high + (low == 0 ? UINT64_C(1) : UINT64_C(0)); }
    double number = (double)high * 0x1p64 + (double)low;
    return value.hi < 0 ? -number : number;
}
typedef int32_t (*Poly)(const rm_graphinv_graph *, rm_graphinv_poly *, rm_graphinv_error_detail *);
static XLOPER12 *charpoly(XLOPER12 *input, Poly function) {
    rm_graphinv_graph graph; rm_graphinv_poly polynomial;
    int status = graph_input(input, &graph);
    if (status != 0) { return error(status); }
    int32_t code = function(&graph, &polynomial, NULL);
    if (code != 0) { int32_t kind = rm_graphinv_error_kind(code); return error(kind == RM_GRAPHINV_INVALID_INPUT || kind == RM_GRAPHINV_NO_VALUE ? xlerrNum : xlerrValue); }
    if (polynomial.degree >= RM_GRAPHINV_POLY_LEN) { return error(xlerrValue); }
    for (size_t i = 0; i <= polynomial.degree; ++i) { coefficients[i].xltype = xltypeNum; coefficients[i].val.num = integer(polynomial.coefficients[i]); }
    result.xltype = xltypeMulti; result.val.array.lparray = coefficients;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)polynomial.degree + 1; return &result;
}
static XLOPER12 *status_error(int32_t code) {
    int32_t kind = rm_graphinv_error_kind(code); return error(kind == RM_GRAPHINV_INVALID_INPUT || kind == RM_GRAPHINV_NO_VALUE ? xlerrNum : xlerrValue);
}
static XLOPER12 *number(double value) { result.xltype = xltypeNum; result.val.num = value; return &result; }
static double unsigned_integer(rm_graphinv_u128 value) { return (double)value.hi * 0x1p64 + (double)value.lo; }
static XLOPER12 *array(const double *values, size_t count) {
    for (size_t i = 0; i < count; ++i) { coefficients[i].xltype = xltypeNum; coefficients[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = coefficients; result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
static int checked_integer(double input, uint32_t *output) {
    if (!(input >= 0 && input <= UINT32_MAX)) { return 0; }
    *output = (uint32_t)input; return (double)*output == input;
}
typedef size_t Value_small;
typedef int32_t (*Call_small)(const rm_graphinv_graph *, Value_small *, rm_graphinv_error_detail *);
static XLOPER12 *small(XLOPER12 *input, Call_small function) {
    rm_graphinv_graph graph; Value_small value; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &value, NULL); return code == 0 ? number((double)value) : status_error(code);
}
typedef uint64_t Value_count64;
typedef int32_t (*Call_count64)(const rm_graphinv_graph *, Value_count64 *, rm_graphinv_error_detail *);
static XLOPER12 *count64(XLOPER12 *input, Call_count64 function) {
    rm_graphinv_graph graph; Value_count64 value; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &value, NULL); return code == 0 ? number((double)value) : status_error(code);
}
typedef rm_graphinv_u128 Value_wide;
typedef int32_t (*Call_wide)(const rm_graphinv_graph *, Value_wide *, rm_graphinv_error_detail *);
static XLOPER12 *wide(XLOPER12 *input, Call_wide function) {
    rm_graphinv_graph graph; Value_wide value; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &value, NULL); return code == 0 ? number(unsigned_integer(value)) : status_error(code);
}
static XLOPER12 *family(double input, int32_t (*function)(size_t, rm_graphinv_u128 *, rm_graphinv_error_detail *)) {
    uint32_t n; rm_graphinv_u128 value; if (!checked_integer(input, &n)) { return error(xlerrNum); }
    int32_t code = function(n, &value, NULL); return code == 0 ? number(unsigned_integer(value)) : status_error(code);
}
static XLOPER12 *walk(XLOPER12 *input, double length, int32_t (*function)(const rm_graphinv_graph *, uint32_t, rm_graphinv_u128 *, rm_graphinv_error_detail *)) {
    rm_graphinv_graph graph; rm_graphinv_u128 value; uint32_t k; int status = graph_input(input, &graph);
    if (status != 0) { return error(status); } if (!checked_integer(length, &k)) { return error(xlerrNum); }
    int32_t code = function(&graph, k, &value, NULL); return code == 0 ? number(unsigned_integer(value)) : status_error(code);
}
static XLOPER12 *spectrum(XLOPER12 *input, XLOPER12 *out, int32_t (*function)(const rm_graphinv_graph *, double *, size_t, size_t *, rm_graphinv_error_detail *)) {
    rm_graphinv_graph graph; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    XLOPER12 converted = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {out, &type};
    if (out == NULL || excel(xlCoerce, &converted, 2, args) != xlretSuccess) { return error(xlerrValue); }
    int valid = (converted.xltype & 0x0fffU) == xltypeMulti && converted.val.array.rows >= 0 && converted.val.array.columns >= 0 && converted.val.array.lparray != NULL;
    size_t length = valid ? (size_t)converted.val.array.rows * (size_t)converted.val.array.columns : 0;
    XLOPER12 *release[] = {&converted}; (void)excel(xlFree, NULL, 1, release);
    if (!valid) { return error(xlerrNum); }
    double values[32]; size_t count = 0; int32_t code = function(&graph, values, length, &count, NULL);
    return code == 0 ? array(values, count) : status_error(code);
}
static XLOPER12 *tutte(XLOPER12 *input, int32_t (*function)(const rm_graphinv_graph *, rm_graphinv_tutte *, rm_graphinv_error_detail *)) {
    rm_graphinv_graph graph; rm_graphinv_tutte polynomial; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &polynomial, NULL); if (code != 0) { return status_error(code); }
    double values[627]; size_t count = 2; values[0] = polynomial.x_degree; values[1] = polynomial.y_degree;
    for (size_t i = 0; i <= polynomial.x_degree; ++i) { for (size_t j = 0; j <= polynomial.y_degree; ++j) { values[count++] = (double)polynomial.coefficients[i * 25 + j]; } }
    return array(values, count);
}
typedef int32_t Value_flag;
typedef int32_t (*Call_flag)(const rm_graphinv_graph *, Value_flag *, rm_graphinv_error_detail *);
static XLOPER12 *flag(XLOPER12 *input, Call_flag function) {
    rm_graphinv_graph graph; Value_flag value = 0; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &value, NULL); return code == 0 ? number(value != 0 ? 1.0 : 0.0) : status_error(code);
}
typedef uint32_t Value_mask;
typedef int32_t (*Call_mask)(const rm_graphinv_graph *, Value_mask *, rm_graphinv_error_detail *);
static XLOPER12 *mask(XLOPER12 *input, Call_mask function) {
    rm_graphinv_graph graph; Value_mask value = 0; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &value, NULL); return code == 0 ? number((double)value) : status_error(code);
}
static XLOPER12 *vertex(XLOPER12 *input, double position, int32_t (*function)(const rm_graphinv_graph *, size_t, size_t *, rm_graphinv_error_detail *)) {
    rm_graphinv_graph graph; size_t value = 0; uint32_t v; int status = graph_input(input, &graph);
    if (status != 0) { return error(status); } if (!checked_integer(position, &v)) { return error(xlerrNum); }
    int32_t code = function(&graph, v, &value, NULL); return code == 0 ? number((double)value) : status_error(code);
}
static XLOPER12 *edges(XLOPER12 *input, int32_t (*function)(const rm_graphinv_graph *, size_t *, size_t, size_t *, rm_graphinv_error_detail *)) {
    rm_graphinv_graph graph; size_t pairs[32] = {0}; size_t count = 0; int status = graph_input(input, &graph);
    if (status != 0) { return error(status); }
    int32_t code = function(&graph, pairs, 16, &count, NULL); if (code != 0) { return status_error(code); }
    if (count > 16) { return error(xlerrValue); }
    double values[33]; values[0] = (double)count;
    for (size_t i = 0; i < 2 * count; ++i) { values[i + 1] = (double)pairs[i]; }
    return array(values, 2 * count + 1);
}
static XLOPER12 *graphout(XLOPER12 *input, int32_t (*function)(const rm_graphinv_graph *, rm_graphinv_graph *, rm_graphinv_error_detail *)) {
    rm_graphinv_graph graph; rm_graphinv_graph line; int status = graph_input(input, &graph); if (status != 0) { return error(status); }
    int32_t code = function(&graph, &line, NULL); if (code != 0) { return status_error(code); }
    if (line.n == 0 || line.n > RM_GRAPHINV_MAX_VERTICES) { return error(xlerrNum); }
    for (uint32_t row = 0; row < line.n; ++row) {
        for (uint32_t col = 0; col < line.n; ++col) {
            XLOPER12 *cell = &coefficients[(size_t)row * line.n + col]; cell->xltype = xltypeNum; cell->val.num = (double)((line.adjacency[row] >> col) & 1U);
        }
    }
    result.xltype = xltypeMulti; result.val.array.lparray = coefficients; result.val.array.rows = (int32_t)line.n; result.val.array.columns = (int32_t)line.n; return &result;
}
#define PARAM_charpoly XLOPER12 *input
#define PARAM_small PARAM_charpoly
#define PARAM_count64 PARAM_charpoly
#define PARAM_wide PARAM_charpoly
#define PARAM_tutte PARAM_charpoly
#define PARAM_family double input
#define PARAM_walk XLOPER12 *input, double k
#define PARAM_flag PARAM_charpoly
#define PARAM_mask PARAM_charpoly
#define PARAM_edges PARAM_charpoly
#define PARAM_graphout PARAM_charpoly
#define PARAM_vertex XLOPER12 *input, double k
#define PARAM_spectrum XLOPER12 *input, XLOPER12 *out
#define ARGS_charpoly input
#define ARGS_small input
#define ARGS_count64 input
#define ARGS_wide input
#define ARGS_tutte input
#define ARGS_family input
#define ARGS_walk input, k
#define ARGS_flag input
#define ARGS_mask input
#define ARGS_edges input
#define ARGS_graphout input
#define ARGS_vertex input, k
#define ARGS_spectrum input, out
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *xll_##name(PARAM_##shape);
#include "udf_list.h"
#undef UDF
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *xll_##name(PARAM_##shape) { return shape(ARGS_##shape, rm_graphinv_##name); }
#include "udf_list.h"
#undef UDF
static int register_udf(const XLOPER12 *module, const char *symbol, const char *id, const char *help, const char *shape) {
    const char *types = "QQ$"; const char *names = "g";
    if (strcmp(shape, "family") == 0) { types = "QB$"; names = "n"; }
    if (strcmp(shape, "walk") == 0) { types = "QQB$"; names = "g,k"; }
    if (strcmp(shape, "vertex") == 0) { types = "QQB$"; names = "g,v"; }
    if (strcmp(shape, "spectrum") == 0) { types = "QQQ$"; names = "g,out"; }
    XLOPER12 values[] = {*module, text(symbol, 1), text(types, 2), text(id, 3), text(names, 4),
        {.val.num = 1, .xltype = xltypeNum}, text("ricemath graphinv", 6), text("", 7), text("", 8), text(help, 9),
        text("Dimensionless graph adjacency range, vertex count n, edge count k, or spectrum output range as named.", 10)};
    XLOPER12 *args[11];
    for (size_t i = 0; i < 11; ++i) { args[i] = &values[i]; }
    XLOPER12 registered = {0};
    return excel(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
}
int xlAutoOpen(void) {
    union { FARPROC address; ExcelCallback function; } loaded = {.address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")};
    callback = loaded.function;
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, "GRAPHINV." #id, help, #shape);
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release); return ok;
}
int xlAutoClose(void) { return 1; }
XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action) {
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1.0) { return error(xlerrValue); }
    result = text("ricemath graphinv", 0); return &result;
}
