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
        const double bad[] = {-1, examples[i].args[1], examples[i].args[2]};
        check(same_result(invoke(module, examples[i].name, bad, examples[i].argc),
                          expected, 0, RM_STEAM_INVALID_INPUT), "addition invalid input");
    }
}
#include <math.h>
static double addition_number(const char *text) {
    char *end = NULL;
    errno = 0;
    const double value = strtod(text, &end);
    check(errno == 0 && end != text && *end == '\0', "reference number");
    return value;
}
static double addition_value(const XLOPER12 *got, const char *field) {
    check(got != NULL, "addition reference export");
    if (got == NULL) { return (double)NAN; }
    if (field == NULL) {
        check(got->xltype == xltypeNum, "conductivity reference scalar");
        return got->xltype == xltypeNum ? got->val.num : (double)NAN;
    }
    check(got->xltype == xltypeMulti && got->val.array.columns == 10, "metastable reference shape");
    if (got->xltype != xltypeMulti || got->val.array.columns != 10) { return (double)NAN; }
    const char *const names[] = {"p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"};
    for (size_t j = 0; j < 10; ++j) {
        if (strcmp(field, names[j]) == 0) { return got->val.array.lparray[j].val.num; }
    }
    check(0, "reference state field"); return (double)NAN;
}
static unsigned addition_reference_line(HMODULE module, char *line, int state) {
    if (line[0] == '#' || strncmp(line, "function", 8) == 0) { return 0; }
    char *fields[7] = {0};
    char *token = strtok(line, "\t\r\n");
    unsigned count = 0;
    while (count < 7 && token != NULL) {
        fields[count] = token; ++count; token = strtok(NULL, "\t\r\n");
    }
    if (count < 6 || strcmp(fields[3], "-") != 0) { return 0; }
    check(state == 0 || count == 7, "reference row width");
    if (state != 0 && count != 7) { return 0; }
    char *field = strchr(fields[0], '.');
    if (field != NULL) { *field = '\0'; ++field; }
    const double args[] = {addition_number(fields[1]), addition_number(fields[2]), 0};
    const double value = addition_value(invoke(module, fields[0], args, 2), field);
    const double expected = addition_number(fields[4]);
    const double scale = addition_number(fields[5]);
    const double bound = state != 0 ? addition_number(fields[6]) * 0x1p-52 * scale : scale * fabs(expected);
    check(fabs(value - expected) <= bound, "addition reference bound");
    return 1;
}
/* Given independent reference rows, conductivity and metastable UDFs meet their bounds. */
static void addition_reference_rows(HMODULE module, const char *filename, int state) {
    FILE *input = fopen(filename, "r");
    check(input != NULL, "addition reference file");
    if (input == NULL) { return; }
    char line[2048]; unsigned checked = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        checked += addition_reference_line(module, line, state);
    }
    check(ferror(input) == 0, "addition reference read");
    check(fclose(input) == 0, "addition reference close");
    check(checked > 10, "addition reference rows checked");
}
