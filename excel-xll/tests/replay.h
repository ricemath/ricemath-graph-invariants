/* Given native result rows, when invoked through the DLL, then Excel bits agree. */
#ifndef RICEMATH_XLL_TESTS_REPLAY_H
#define RICEMATH_XLL_TESTS_REPLAY_H
#include <stdlib.h>
static double replay_integer(uint64_t low, uint64_t high, int negative) {
    if (negative) { low = ~low + UINT64_C(1); high = ~high + (low == 0 ? UINT64_C(1) : UINT64_C(0)); }
    double value = (double)high * 0x1p64 + (double)low;
    return negative ? -value : value;
}
static size_t replay_words(char *text, uint64_t *words, size_t capacity, int base) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; char *end = text;
    while (*end != '\0' && count < capacity) {
        char *start = end; words[count++] = strtoull(start, &end, base);
        if (end == start) { return capacity + 1; }
        if (*end == ',') { ++end; } else if (*end != '\0') { return capacity + 1; }
    }
    return *end == '\0' ? count : capacity + 1;
}
static size_t replay_numbers(const char *shape, const uint64_t *words, size_t count, double *want) {
    if (strcmp(shape, "charpoly") == 0) {
        if (count < 3 || words[0] > 32 || count != 1 + 2 * (words[0] + 1)) { return 628; }
        for (size_t i = 1; i < count; i += 2) { want[(i - 1) / 2] = replay_integer(words[i], words[i + 1], (words[i + 1] >> 63) != 0); }
        return (count - 1) / 2;
    }
    if (strcmp(shape, "spectrum") == 0) { for (size_t i = 0; i < count; ++i) { memcpy(&want[i], &words[i], sizeof(double)); } return count; }
    if (strcmp(shape, "tutte") == 0 || strcmp(shape, "small") == 0 || strcmp(shape, "count64") == 0 || strcmp(shape, "flag") == 0 ||
        strcmp(shape, "mask") == 0 || strcmp(shape, "vertex") == 0 || strcmp(shape, "edges") == 0) {
        for (size_t i = 0; i < count; ++i) { want[i] = (double)words[i]; } return count;
    }
    if (count != 2) { return 628; } want[0] = replay_integer(words[0], words[1], 0); return 1;
}
static int replay_array(const XLOPER12 *actual, const double *want, size_t length) {
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)length || actual->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (actual->val.array.lparray[i].xltype != xltypeNum || !bits_equal(actual->val.array.lparray[i].val.num, want[i])) { return 0; } }
    return 1;
}
static int replay_matrix(const XLOPER12 *actual, const uint64_t *words, size_t count) {
    if (count != 33 || words[0] > 32) { return 0; }
    if (words[0] == 0) { return actual->xltype == xltypeErr && actual->val.err == xlerrNum; }
    int32_t side = (int32_t)words[0];
    if (actual->xltype != xltypeMulti || actual->val.array.rows != side || actual->val.array.columns != side || actual->val.array.lparray == NULL) { return 0; }
    for (uint64_t i = 0; i < words[0] * words[0]; ++i) {
        if (!bits_equal(actual->val.array.lparray[i].val.num, (double)((words[1 + i / words[0]] >> (i % words[0])) & 1U))) { return 0; }
    }
    return 1;
}
static int replay_value(const XLOPER12 *actual, const char *shape, const uint64_t *words, size_t count, int code) {
    if (actual == NULL) { return 0; }
    if (code != 0) { int kind = code & 255; return actual->xltype == xltypeErr && actual->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    double want[627]; size_t length = replay_numbers(shape, words, count, want); if (length > 627) { return 0; }
    if (strcmp(shape, "graphout") == 0) { return replay_matrix(actual, words, count); }
    int array = strcmp(shape, "edges") == 0 || strcmp(shape, "charpoly") == 0 || strcmp(shape, "spectrum") == 0 || strcmp(shape, "tutte") == 0;
    if (!array) { return length == 1 && actual->xltype == xltypeNum && bits_equal(actual->val.num, want[0]); }
    return replay_array(actual, want, length);
}
static const XLOPER12 *replay_call(HMODULE dll, const char *name, const char *shape, const uint64_t *args, size_t count) {
    char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name);
    union { FARPROC address; XLOPER12 *(*graph)(XLOPER12 *); XLOPER12 *(*family)(double); XLOPER12 *(*walk)(XLOPER12 *, double); XLOPER12 *(*spectrum)(XLOPER12 *, XLOPER12 *); } call = {.address = GetProcAddress(dll, symbol)};
    if (call.address == NULL || count == 0) { return NULL; }
    if (strcmp(shape, "family") == 0) { return count == 1 ? call.family((double)args[0]) : NULL; }
    if (args[0] > 32 || count < 33) { return NULL; }
    XLOPER12 cells[1024]; uint32_t n = (uint32_t)args[0];
    for (uint32_t i = 0; i < n * n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = (double)((args[1 + i / n] >> (i % n)) & 1U); }
    XLOPER12 graph = {.val.array = {cells, (int32_t)n, (int32_t)n}, .xltype = xltypeMulti};
    if (strcmp(shape, "walk") == 0 || strcmp(shape, "vertex") == 0) { return count == 34 ? call.walk(&graph, (double)args[33]) : NULL; }
    if (strcmp(shape, "spectrum") == 0) {
        XLOPER12 out = {.val.array = {cells, 1, count == 34 && args[33] <= 32 ? (int32_t)args[33] : 0}, .xltype = xltypeMulti};
        return call.spectrum(&graph, &out);
    }
    return call.graph(&graph);
}
static int replay_fields(char *line, char **fields) {
    char *cursor = line;
    for (size_t i = 0; i < 7; ++i) { fields[i] = cursor; cursor = strchr(cursor, '\t'); if (cursor == NULL) { return 0; } *cursor++ = '\0'; }
    fields[7] = cursor; return strchr(cursor, '\t') == NULL && strcmp(fields[0], "R") == 0;
}
static const char *replay_shape(const char *name) {
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { if (strcmp(rows[i].symbol + 4, name) == 0) { return rows[i].shape; } } return NULL;
}
static int replay_row(HMODULE dll, char **fields, const char *shape) {
    uint64_t args[34]; uint64_t words[627]; size_t nargs = replay_words(fields[4], args, 34, 10);
    size_t count = replay_words(fields[6], words, 627, 16);
    char *end = NULL; long code = strtol(fields[5], &end, 10);
    if (end == fields[5] || *end != '\0' || code < 0 || code > 65535) { return 0; }
    return nargs <= 34 && count <= 627 && replay_value(replay_call(dll, fields[2], shape, args, nargs), shape, words, count, (int)code);
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[32768]; unsigned total = 0; unsigned checked = 0; unsigned skipped = 0; unsigned differences = 0; unsigned long end = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { differences += (unsigned)ended; ended = 1; end = strtoul(line + 4, NULL, 10); continue; }
        char *fields[8];
        if (!replay_fields(line, fields) || ended) { ++differences; continue; }
        ++total; const char *shape = replay_shape(fields[2]);
        if (shape == NULL || strcmp(fields[1], "f32") == 0) { ++skipped; continue; }
        ++checked; int ok = replay_row(dll, fields, shape);
        if (!ok && differences++ < 10) { (void)fprintf(stderr, "XLL difference: %s %s\n", fields[2], fields[3]); }
    }
    if (ferror(file) || !ended || total != end || checked == 0) { ++differences; }
    (void)fclose(file); (void)printf("XLL replay: %u rows checked, %u unregistered/precision rows skipped, %u total, %u differences\n", checked, skipped, total, differences);
    return differences;
}

#endif
