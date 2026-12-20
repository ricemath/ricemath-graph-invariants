/* Given the guide, when the XLL runs, then its table and example agree. */
#ifndef RICEMATH_XLL_TESTS_DOCS_H
#define RICEMATH_XLL_TESTS_DOCS_H
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->";
static void docs_trim(char *line) {
    char *end = strchr(line, '\n'); if (end != NULL) { *end = '\0'; }
    end = strchr(line, '\r'); if (end != NULL) { *end = '\0'; }
}
static unsigned docs_table(const char *line, unsigned *seen) {
    if (strncmp(line, "| `GRAPHINV.", 12) != 0) { return 0; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        char prefix[160];
        (void)snprintf(prefix, sizeof prefix, "| `%s` |", rows[i].id);
        if (strncmp(line, prefix, strlen(prefix)) == 0) { ++seen[i]; return 0; }
    }
    (void)fprintf(stderr, "XLL docs unknown function: %s\n", line); return 1;
}
static int docs_example(HMODULE dll, char lines[4][256]) {
    /* Path on four vertices; the exported bridge receives the adjacency range. */
    const uint64_t graph[33] = {4, 2, 5, 10, 4};
    const char *names[] = {"spanning_tree_count", "diameter", "independence_number"};
    const char *ids[] = {"SPANNING_TREE_COUNT", "DIAMETER", "INDEPENDENCE_NUMBER"};
    for (size_t i = 0; i < 3; ++i) {
        const XLOPER12 *value = replay_call(dll, names[i], "small", graph, 33);
        if (value == NULL || value->xltype != xltypeNum) { return 0; }
        (void)snprintf(lines[i], 256, "GRAPHINV.%s(P4): %.12g", ids[i], value->val.num);
    }
    const uint64_t invalid[] = {17};
    const XLOPER12 *value = replay_call(dll, "labeled_graph_count", "family", invalid, 1);
    if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 0; }
    (void)snprintf(lines[3], 256, "GRAPHINV.LABELED_GRAPH_COUNT(17): #NUM!"); return 1;
}
static unsigned docs_output(FILE *file, char lines[4][256], unsigned *line_number) {
    char line[1024];
    for (size_t i = 0; i < 5; ++i) {
        const char *expected = i == 4 ? "```" : lines[i];
        int read = fgets(line, sizeof line, file) != NULL; ++*line_number;
        if (read) { docs_trim(line); }
        if (!read || strcmp(line, expected) != 0) {
            (void)fprintf(stderr, "XLL docs line %u: expected [%s], found [%s]\n", *line_number, expected, read ? line : "<end of file>"); return 1;
        }
        if (i < 4) { (void)puts(lines[i]); }
    }
    return 0;
}
static unsigned docs_check(HMODULE dll) {
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL docs: missing docs/excel-xll.md\n"); return 1; }
    char lines[4][256];
    if (!docs_example(dll, lines)) { (void)fclose(file); (void)fprintf(stderr, "XLL docs: example UDF failed\n"); return 1; }
    unsigned seen[sizeof rows / sizeof rows[0]] = {0};
    char line[1024]; unsigned line_number = 0; unsigned differences = 0; unsigned blocks = 0; int after_marker = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        ++line_number; docs_trim(line); differences += docs_table(line, seen);
        if (after_marker) {
            if (strcmp(line, "```text") != 0) { (void)fprintf(stderr, "XLL docs line %u: expected [```text], found [%s]\n", line_number, line); ++differences; }
            else { unsigned difference = docs_output(file, lines, &line_number); differences += difference; if (difference != 0) { break; } }
            after_marker = 0;
        }
        if (strcmp(line, docs_marker) == 0) { ++blocks; after_marker = 1; }
    }
    if (ferror(file) || blocks != 1 || after_marker) { (void)fprintf(stderr, "XLL docs: missing or duplicate example block\n"); ++differences; }
    (void)fclose(file);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (seen[i] != 1) { (void)fprintf(stderr, "XLL docs function %s: expected one table row, found %u\n", rows[i].id, seen[i]); ++differences; }
    }
    return differences;
}

#endif
