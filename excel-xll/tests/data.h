/* Given the reference files of tests/data/, when each added UDF runs through the DLL, then it agrees with them. */
#ifndef RICEMATH_XLL_TESTS_DATA_H
#define RICEMATH_XLL_TESTS_DATA_H
#include <math.h>
static const char *const data_files[] = {"chromatic_more", "domination", "families_euler", "families_more", "matching_more", "metric_more", "tutte_more"};
static unsigned data_seen[sizeof added / sizeof added[0]];
/* Parse "n:a-b,c-d" (or "n:" or "n:-") into the replay words: n, then one adjacency word per vertex. */
static int data_graph(const char *text, uint64_t *args) {
    char *end = NULL; unsigned long n = strtoul(text, &end, 10);
    if (end == text || *end != ':' || n > 32) { return 0; }
    args[0] = n; for (size_t i = 1; i < 33; ++i) { args[i] = 0; }
    for (const char *cursor = end + 1; *cursor != '\0' && *cursor != '-';) {
        char *next = NULL; unsigned long a = strtoul(cursor, &next, 10);
        if (*next != '-') { return 0; }
        unsigned long b = strtoul(next + 1, &next, 10);
        if (a >= n || b >= n) { return 0; }
        args[1 + a] |= UINT64_C(1) << b; args[1 + b] |= UINT64_C(1) << a;
        cursor = *next == ',' ? next + 1 : next;
        if (*next != ',' && *next != '\0') { return 0; }
    }
    return 1;
}
static int data_close(double actual, double want) { return fabs(actual - want) <= 1e-12 * fabs(want); }
static int data_list(const XLOPER12 *actual, const char *text) {
    if (actual->xltype != xltypeMulti) { return 0; }
    int32_t index = 0; const char *cursor = text; char *end = NULL;
    while (*cursor != '\0') {
        double want = strtod(cursor, &end);
        if (end == cursor || index >= actual->val.array.columns) { return 0; }
        double got = actual->val.array.lparray[index].val.num; ++index;
        if (!data_close(got, want)) { return 0; }
        cursor = *end == ',' ? end + 1 : end;
    }
    return index == actual->val.array.columns;
}
static int data_matrix(const XLOPER12 *actual, const char *text) {
    uint64_t words[33]; if (!data_graph(text, words)) { return 0; }
    if (words[0] == 0) { return actual->xltype == xltypeErr && actual->val.err == xlerrNum; }
    uint64_t side = words[0];
    if (actual->xltype != xltypeMulti || (uint64_t)actual->val.array.rows != side || (uint64_t)actual->val.array.columns != side) { return 0; }
    for (uint64_t i = 0; i < side * side; ++i) {
        if (!data_close(actual->val.array.lparray[i].val.num, (double)((words[1 + i / side] >> (i % side)) & 1U))) { return 0; }
    }
    return 1;
}
static int data_value(const XLOPER12 *actual, const char *shape, const char *error, const char *want) {
    if (actual == NULL) { return 0; }
    if (strcmp(error, "-") != 0) { return actual->xltype == xltypeErr && actual->val.err == xlerrNum; }
    if (strcmp(shape, "charpoly") == 0) { return data_list(actual, want); }
    if (strcmp(shape, "graphout") == 0) { return data_matrix(actual, want); }
    if (strcmp(shape, "edges") == 0) { return actual->xltype == xltypeMulti && data_close(actual->val.array.lparray[0].val.num, strtod(want, NULL)); }
    return actual->xltype == xltypeNum && data_close(actual->val.num, strtod(want, NULL));
}
static int data_row(HMODULE dll, char **fields, size_t slot) {
    const char *shape = added_shape(fields[0]); uint64_t args[34] = {0}; size_t count = 33;
    if (shape == NULL) { return 1; }
    if (strcmp(fields[2], "-") == 0) { args[0] = strtoull(fields[3], NULL, 10); count = 1; }
    else if (!data_graph(fields[2], args)) { return 1; }
    if (strcmp(shape, "walk") == 0 || strcmp(shape, "vertex") == 0) { args[33] = strtoull(fields[3], NULL, 10); count = 34; }
    ++data_seen[slot];
    return data_value(replay_call(dll, fields[0], shape, args, count), shape, fields[4], fields[5]);
}
static unsigned data_file(HMODULE dll, const char *stem) {
    char path[128]; (void)snprintf(path, sizeof path, "tests/data/%s.tsv", stem);
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)fprintf(stderr, "missing reference file: %s\n", path); return 1; }
    char line[8192]; unsigned differences = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[7] = {NULL}; char *cursor = line; size_t found = 0;
        if (line[0] == '#' || line[0] == '\n') { continue; }
        for (; found < 7 && cursor != NULL; ++found) { fields[found] = cursor; cursor = strpbrk(cursor, "\t\n"); if (cursor != NULL) { *cursor++ = '\0'; } }
        size_t slot = added_slot(fields[0]);
        if (found < 6 || slot == SIZE_MAX) { continue; }
        if (!data_row(dll, fields, slot)) { (void)fprintf(stderr, "reference difference: %s %s %s\n", path, fields[0], fields[1]); ++differences; }
    }
    (void)fclose(file); return differences;
}
static unsigned data_check(HMODULE dll) {
    unsigned differences = 0;
    unsigned checked = 0;
    for (size_t i = 0; i < sizeof data_files / sizeof data_files[0]; ++i) { differences += data_file(dll, data_files[i]); }
    for (size_t i = 0; i < sizeof added / sizeof added[0]; ++i) {
        checked += data_seen[i];
        if (data_seen[i] == 0) { (void)fprintf(stderr, "no reference row for %s\n", added[i]); ++differences; }
    }
    (void)printf("XLL reference data: %u rows checked, %u differences\n", checked, differences); return differences;
}

#endif
