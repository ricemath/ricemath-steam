/* Given the XLL exports, compare their example output and registered ids with the guide. */
static void docs_example(HMODULE module, char lines[4][256]) {
    const struct {
        const char *symbol, *label;
        double first, second;
        int unary;
    } examples[] = {
        {"saturation_pressure", "STEAM.SATURATION_PRESSURE(373.15)", 373.15, 0, 1},
        {"surface_tension", "STEAM.SURFACE_TENSION(300)", 300, 0, 1},
        {"viscosity", "STEAM.VISCOSITY(1000, 300)", 1000, 300, 0},
        {"saturation_pressure", "STEAM.SATURATION_PRESSURE(-1)", -1, 0, 1}
    };
    for (uint64_t i = 0; i < 4; ++i) {
        const double args[] = {examples[i].first, examples[i].second, 0};
        const XLOPER12 *result = invoke(module, examples[i].symbol, args,
                                       examples[i].unary != 0 ? 1 : 2);
        check(result != NULL, "document example export");
        if (result == NULL) { continue; }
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
        for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) {
            if (strstr(line, required[i]) != NULL) { found[i] = 1; }
        }
        for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
            char prefix[128];
            (void)snprintf(prefix, sizeof prefix, "| `%s` |", rows[i].name);
            if (strncmp(line, prefix, strlen(prefix)) == 0) { ++documented[i]; }
        }
        stage = docs_line(line, expected, &example_line, stage, &different);
    }
    check(ferror(document) == 0, "read guide");
    check(fclose(document) == 0, "close guide");
    check(stage == 3 && example_line == 4, "complete four-line example block");
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(documented[i] == 1, rows[i].name); }
    for (size_t i = 0; i < sizeof required / sizeof required[0]; ++i) { check(found[i] != 0, required[i]); }
}
static void docs(HMODULE module) {
    char expected[4][256] = {{0}};
    docs_example(module, expected);
    docs_guide(expected);
}

/* Given the five additions, worksheet results and invalid inputs match the C ABI. */
static void additions(HMODULE module) {
    const struct { const char *name; double args[3]; int argc, state; } examples[] = {
        {"thermal_conductivity", {20, 620, 0}, 2, 0},
        {"thermal_conductivity_rho_t", {222, 647.35, 0}, 2, 0},
        {"region2_metastable", {1, 450, 0}, 2, 1},
        {"dielectric_constant", {300, 997, 0}, 2, 0},
        {"refractive_index", {273.15, 999.84, 0.589}, 3, 0}
    };
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; ++i) {
        double expected[10] = {0}; int count = 0;
        for (size_t j = 0; j < sizeof references / sizeof references[0]; ++j) {
            if (strcmp(examples[i].name, references[j].name) == 0) {
                check(references[j].call(examples[i].args, expected, &count) == 0, "addition C example");
            }
        }
        check(same_result(invoke(module, examples[i].name, examples[i].args, examples[i].argc),
                          expected, count, 0), "addition result bits and shape");
        char output[64];
        (void)snprintf(output, sizeof output, "%.15g", expected[examples[i].state != 0 ? 5 : 0]);
        FILE *document = fopen("docs/excel-xll.md", "r");
        check(document != NULL, "addition document");
        if (document != NULL) {
            char line[2048]; int found = 0;
            while (fgets(line, sizeof line, document) != NULL) {
                if (strstr(line, output) != NULL) { found = 1; }
            }
            check(found, "addition documented output");
            check(ferror(document) == 0 && fclose(document) == 0, "addition document read");
        }
        double bad[] = {-1, examples[i].args[1], examples[i].args[2]};
        check(same_result(invoke(module, examples[i].name, bad, examples[i].argc),
                          expected, 0, RM_STEAM_INVALID_INPUT), "addition invalid input");
    }
}
/* Given independent reference rows, conductivity and metastable UDFs meet their bounds. */
static void addition_reference_rows(HMODULE module, const char *filename, int state) {
    FILE *input = fopen(filename, "r");
    check(input != NULL, "addition reference file");
    if (input == NULL) { return; }
    char line[2048]; unsigned checked = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        char name[128], error[32]; double args[3] = {0}, expected = 0, scale = 0, k = 0;
        const int fields = sscanf(line, "%127[^\t]\t%lf\t%lf\t%31[^\t]\t%lf\t%lf\t%lf",
                                  name, &args[0], &args[1], error, &expected, &scale, &k);
        if (fields < 6 || strcmp(error, "-") != 0) { continue; }
        char *field = strchr(name, '.');
        if (field != NULL) { *field = '\0'; ++field; }
        const XLOPER12 *got = invoke(module, name, args, 2);
        check(got != NULL, "addition reference export");
        if (got == NULL) { continue; }
        double value = 0;
        if (state != 0) {
            const char *const names[] = {"p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"};
            check(got->xltype == xltypeMulti && got->val.array.columns == 10, "metastable reference shape");
            if (got->xltype != xltypeMulti || got->val.array.columns != 10) { continue; }
            for (size_t j = 0; j < 10; ++j) {
                if (field != NULL && strcmp(field, names[j]) == 0) { value = got->val.array.lparray[j].val.num; }
            }
        } else {
            check(got->xltype == xltypeNum, "conductivity reference scalar");
            if (got->xltype != xltypeNum) { continue; }
            value = got->val.num;
        }
        const double bound = state != 0 ? k * 0x1p-52 * scale : scale * fabs(expected);
        check(fabs(value - expected) <= bound, "addition reference bound"); ++checked;
    }
    check(ferror(input) == 0 && fclose(input) == 0, "addition reference read");
    check(checked > 10, "addition reference rows checked");
}
