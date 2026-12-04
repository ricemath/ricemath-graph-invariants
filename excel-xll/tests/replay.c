/* Given native result rows, when invoked through the DLL, then Excel bits agree. */
#include <stdlib.h>
#include <inttypes.h>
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
static int replay_value(const XLOPER12 *actual, const char *shape, const uint64_t *words, size_t count, int code) {
    if (actual == NULL) { return 0; }
    if (code != 0) { int kind = code & 255; return actual->xltype == xltypeErr && actual->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue); }
    double want[627]; size_t length = 0;
    if (strcmp(shape, "charpoly") == 0) {
        if (count < 3 || words[0] > 32 || count != 1 + 2 * (words[0] + 1)) { return 0; }
        for (size_t i = 1; i < count; i += 2) { want[length++] = replay_integer(words[i], words[i + 1], (words[i + 1] >> 63) != 0); }
    } else if (strcmp(shape, "spectrum") == 0) {
        for (size_t i = 0; i < count; ++i) { memcpy(&want[length++], &words[i], sizeof(double)); }
    } else if (strcmp(shape, "tutte") == 0 || strcmp(shape, "small") == 0 || strcmp(shape, "count64") == 0) {
        for (size_t i = 0; i < count; ++i) { want[length++] = (double)words[i]; }
    } else {
        if (count != 2) { return 0; } want[length++] = replay_integer(words[0], words[1], 0);
    }
    int array = strcmp(shape, "charpoly") == 0 || strcmp(shape, "spectrum") == 0 || strcmp(shape, "tutte") == 0;
    if (!array) { return length == 1 && actual->xltype == xltypeNum && bits_equal(actual->val.num, want[0]); }
    if (actual->xltype != xltypeMulti || actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)length || actual->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (actual->val.array.lparray[i].xltype != xltypeNum || !bits_equal(actual->val.array.lparray[i].val.num, want[i])) { return 0; } }
    return 1;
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
    if (strcmp(shape, "walk") == 0) { return count == 34 ? call.walk(&graph, (double)args[33]) : NULL; }
    if (strcmp(shape, "spectrum") == 0) {
        XLOPER12 out = {.val.array = {cells, 1, count == 34 && args[33] <= 32 ? (int32_t)args[33] : 0}, .xltype = xltypeMulti};
        return call.spectrum(&graph, &out);
    }
    return call.graph(&graph);
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "missing results file: %s\n", path); return 1; }
    char line[32768]; unsigned total = 0, checked = 0, skipped = 0, differences = 0, end = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (sscanf(line, "END %u", &end) == 1) { if (ended) { ++differences; } ended = 1; continue; }
        char *fields[8] = {NULL}; char *cursor = line;
        for (size_t i = 0; i < 8; ++i) { fields[i] = cursor; cursor = strchr(cursor, '\t'); if (cursor == NULL) { break; } *cursor++ = '\0'; }
        if (fields[7] == NULL || cursor != NULL || strcmp(fields[0], "R") != 0 || ended) { ++differences; continue; }
        ++total; const char *shape = NULL;
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { if (strcmp(rows[i].symbol + 4, fields[2]) == 0) { shape = rows[i].shape; } }
        if (shape == NULL || strcmp(fields[1], "f32") == 0) { ++skipped; continue; }
        uint64_t args[34], words[627]; size_t nargs = replay_words(fields[4], args, 34, 10), count = replay_words(fields[6], words, 627, 16);
        int ok = nargs <= 34 && count <= 627 && replay_value(replay_call(dll, fields[2], shape, args, nargs), shape, words, count, atoi(fields[5]));
        ++checked; if (!ok && differences++ < 10) { (void)fprintf(stderr, "XLL difference: %s %s\n", fields[2], fields[3]); }
    }
    if (ferror(file) || !ended || total != end || checked == 0) { ++differences; }
    (void)fclose(file); (void)printf("XLL replay: %u rows checked, %u unregistered/precision rows skipped, %u total, %u differences\n", checked, skipped, total, differences);
    return differences;
}
