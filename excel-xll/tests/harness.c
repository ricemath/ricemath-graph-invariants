/* Given the XLL, when opened and called, then registration and C results agree. */
#include "xll_abi.h"
#include "ricemath_graphinv.h"
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <corecrt.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <winnt.h>

typedef int32_t (*Poly)(const rm_graphinv_graph *, rm_graphinv_poly *, rm_graphinv_error_detail *);
typedef XLOPER12 *(*Udf)(XLOPER12 *);
static const struct { const char *symbol; const char *id; const char *help; Poly call; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "GRAPHINV." #id, help, rm_graphinv_##name},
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
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { check(args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti); if (coerce_failure) { return 1; } *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 11) { ++failures; return 1; }
    check(text_is(args[0], "test") && text_is(args[2], "QQ$") && text_is(args[6], "ricemath graphinv"));
    int found = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (text_is(args[1], rows[i].symbol)) { check(text_is(args[3], rows[i].id) && text_is(args[9], rows[i].help)); ++registered[i]; found = 1; }
    }
    check(found); result->xltype = xltypeNum; result->val.num = 1.0; return xlretSuccess;
}
static int bits_equal(double left, double right) {
    uint64_t left_bits;
    uint64_t right_bits;
    memcpy(&left_bits, &left, sizeof left_bits); memcpy(&right_bits, &right, sizeof right_bits);
    return left_bits == right_bits;
}
static void compare_polynomial(const XLOPER12 *actual, const rm_graphinv_poly *expected) {
    if (actual == NULL || actual->xltype != xltypeMulti || actual->val.array.rows != 1 ||
        expected->degree >= RM_GRAPHINV_POLY_LEN || actual->val.array.columns != (int32_t)expected->degree + 1 ||
        actual->val.array.lparray == NULL) { check(0); return; }
    for (size_t j = 0; j <= expected->degree; ++j) {
        rm_graphinv_i128 word = expected->coefficients[j];
        double value = word.hi < 0 ? -(double)(~word.lo + UINT64_C(1)) : (double)word.lo;
        check(actual->val.array.lparray[j].xltype == xltypeNum && bits_equal(value, actual->val.array.lparray[j].val.num));
    }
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
    XLOPER12 cells[4] = {{.val.num = 0, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum},
                         {.val.num = 1, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
    XLOPER12 input = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    rm_graphinv_graph graph;
    check(rm_graphinv_graph_path(2, &graph, NULL) == 0);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        check(registered[i] == 1);
        union { FARPROC address; Udf function; } loaded = {.address = GetProcAddress(dll, rows[i].symbol)};
        Udf call = loaded.function;
        if (call == NULL) { ++failures; continue; }
        rm_graphinv_poly expected;
        check(rows[i].call(&graph, &expected, NULL) == 0);
        const XLOPER12 *actual = call(&input);
        compare_polynomial(actual, &expected);
        XLOPER12 invalid_cells[4] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum},
                                   {.val.num = 0, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum}};
        XLOPER12 invalid = {.val.array = {invalid_cells, 2, 2}, .xltype = xltypeMulti};
        actual = call(&invalid); check(actual->xltype == xltypeErr && actual->val.err == xlerrNum);
        XLOPER12 nonsquare = {.val.array = {cells, 2, 3}, .xltype = xltypeMulti};
        actual = call(&nonsquare); check(actual->xltype == xltypeErr && actual->val.err == xlerrNum);
        coerce_failure = 1; actual = call(&input); check(actual->xltype == xltypeErr && actual->val.err == xlerrValue); coerce_failure = 0;
    }
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(text_is(info(&action), "ricemath graphinv")); check(close() == 1); check(frees >= 9);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL: %u UDFs checked, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
