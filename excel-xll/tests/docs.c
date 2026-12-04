/* Given the XLL exports, compare their example output and registered ids with the guide. */
static void docs_example(HMODULE module, char lines[4][256]) {
    const struct {
        const char *symbol, *label;
        double first, second;
        int unary;
    } examples[] = {
        {"xll_saturation_pressure", "STEAM.SATURATION_PRESSURE(373.15)", 373.15, 0, 1},
        {"xll_surface_tension", "STEAM.SURFACE_TENSION(300)", 300, 0, 1},
        {"xll_viscosity", "STEAM.VISCOSITY(1000, 300)", 1000, 300, 0},
        {"xll_saturation_pressure", "STEAM.SATURATION_PRESSURE(-1)", -1, 0, 1}
    };
    for (uint64_t i = 0; i < 4; ++i) {
        FARPROC address = GetProcAddress(module, examples[i].symbol);
        XLOPER12 *(*one)(double) = NULL;
        XLOPER12 *(*two)(double, double) = NULL;
        check(address != NULL, "document example export");
        if (address == NULL) { continue; }
        const XLOPER12 *result = NULL;
        if (examples[i].unary != 0) {
            memcpy((void *)&one, (const void *)&address, sizeof one);
            result = one(examples[i].first);
        } else {
            memcpy((void *)&two, (const void *)&address, sizeof two);
            result = two(examples[i].first, examples[i].second);
        }
        if (i < 3) {
            check(result->xltype == xltypeNum, "document example numeric result");
            if (result->xltype != xltypeNum) { continue; }
            (void)snprintf(lines[i], 256, "%s = %.12g", examples[i].label, result->val.num);
        } else {
            check(result->xltype == xltypeErr && result->val.err == xlerrNum,
                  "document example #NUM!");
            (void)snprintf(lines[i], 256, "%s = #NUM!", examples[i].label);
        }
        (void)puts(lines[i]);
    }
}
static unsigned docs_line(const char *line, char expected[4][256], unsigned *index,
                          unsigned stage, int *different) {
    if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
        check(stage == 0, "single example marker"); return 1;
    }
    if (stage == 1) {
        check(strcmp(line, "```text") == 0, "example text fence"); return 2;
    }
    if (stage != 2) { return stage; }
    if (strcmp(line, "```") == 0) {
        if (*index < 4 && *different == 0) {
            (void)fprintf(stderr, "Example line %u differs: document: <end>\nXLL: %s\n",
                          *index + 1, expected[*index]);
            check(0, "document example line missing"); *different = 1;
        }
        return 3;
    }
    const char *wanted = *index < 4 ? expected[*index] : "<end>";
    if (strcmp(line, wanted) != 0 && *different == 0) {
        (void)fprintf(stderr, "Example line %u differs: document: %s\nXLL: %s\n",
                      *index + 1, line, wanted);
        check(0, "document example differs"); *different = 1;
    }
    ++*index;
    return stage;
}
static void docs_guide(char expected[4][256]) {
    FILE *document = fopen("docs/excel-xll.md", "r");
    check(document != NULL, "open docs/excel-xll.md");
    if (document == NULL) { return; }
    unsigned documented[sizeof rows / sizeof rows[0]] = {0};
    char line[2048];
    unsigned stage = 0;
    unsigned example_line = 0;
    int different = 0;
    const char *required[] = {"not signed", "Unblock", "SmartScreen", "Owner steps",
                              "public reference", "Microsoft SDK", "size checks"};
    unsigned found[sizeof required / sizeof required[0]] = {0};
    while (fgets(line, sizeof line, document) != NULL) {
        char *newline = strpbrk(line, "\r\n");
        if (newline != NULL) { *newline = '\0'; }
        check(strstr(line, "TODO") == NULL, "guide has no TODO");
        for (uint64_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
            if (strstr(line, required[i]) != NULL) { found[i] = 1; }
        }
        for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
            char prefix[128];
            (void)snprintf(prefix, sizeof prefix, "| `%s` |", rows[i].name);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++documented[i]; }
        }
        stage = docs_line(line, expected, &example_line, stage, &different);
    }
    check(ferror(document) == 0, "read guide");
    check(fclose(document) == 0, "close guide");
    check(stage == 3 && example_line == 4, "complete four-line example block");
    for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        check(documented[i] == 1, rows[i].name);
    }
    for (uint64_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
        check(found[i] != 0, required[i]);
    }
}
static void docs(HMODULE module) {
    char expected[4][256] = {{0}};
    docs_example(module, expected);
    docs_guide(expected);
}
