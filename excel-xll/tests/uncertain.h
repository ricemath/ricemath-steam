/* The _U functions of the XLL: the reference table, the notes, the unavailable rows and the errors.
 * Included by harness.c. */
static const XLOPER12 *call_u(HMODULE module, const char *name, const double *args, int inputs) {
    char symbol[128];
    if (snprintf(symbol, sizeof symbol, "xll_%s_u", name) < 0) { return NULL; }
    FARPROC address = GetProcAddress(module, symbol);
    if (address == NULL) { return NULL; }
    const double *a = args;
    if (inputs == 1) {
        XLOPER12 *(*f)(double, double) = NULL;
        memcpy((void *)&f, (const void *)&address, sizeof f); return f(a[0], a[1]);
    }
    if (inputs == 2) {
        XLOPER12 *(*f)(double, double, double, double) = NULL;
        memcpy((void *)&f, (const void *)&address, sizeof f); return f(a[0], a[1], a[2], a[3]);
    }
    XLOPER12 *(*f)(double, double, double, double, double, double) = NULL;
    memcpy((void *)&f, (const void *)&address, sizeof f); return f(a[0], a[1], a[2], a[3], a[4], a[5]);
}
static int note_is(const XLOPER12 *cell, const char *prefix) {
    const uint64_t length = strlen(prefix);
    if (cell->xltype != xltypeStr || cell->val.str == NULL || cell->val.str[0] < length) { return 0; }
    for (uint64_t i = 0; i < length; ++i) { if (cell->val.str[i + 1] != (unsigned char)prefix[i]) { return 0; } }
    return 1;
}
static void reference_row(HMODULE module, char *line, unsigned *checked) {
    char *fields[16] = {0};
    int count = 0;
    for (char *cursor = line; count < 16; ++count) {
        fields[count] = cursor;
        char *tab = strpbrk(cursor, "\t\r\n");
        if (tab == NULL) { count++; break; }
        const char end = *tab; *tab = '\0'; cursor = tab + 1;
        if (end != '\t') { count++; break; }
    }
    if (count < 5) { check(0, "reference row"); return; }
    const char *name = strcmp(fields[0], "conductivity_background") == 0 ? "thermal_conductivity_background" : fields[0];
    double x[3] = {0};
    double args[6] = {0};
    double sum = 0;
    int inputs = 0;
    for (const char *token = strtok(fields[1], ","); token != NULL && inputs < 3; token = strtok(NULL, ",")) { x[inputs++] = strtod(token, NULL); }
    for (int i = 0; i < inputs; ++i) { args[i] = x[i]; args[inputs + i] = 1e-9 * fabs(x[i]); }
    for (int i = 0; i < count - 4 && i < inputs; ++i) {
        const double term = strtod(fields[4 + i], NULL) * args[inputs + i];
        sum += term * term;
    }
    const double expected = sqrt(sum);
    const double value = strtod(fields[3], NULL);
    const long index = strtol(fields[2], NULL, 10);
    const XLOPER12 *got = call_u(module, name, args, inputs);
    check(got != NULL && got->xltype == xltypeMulti && got->val.array.columns == 3 && index < got->val.array.rows, name);
    if (got == NULL || got->xltype != xltypeMulti || index >= got->val.array.rows) { return; }
    const XLOPER12 *row = got->val.array.lparray + (ptrdiff_t)3 * index;
    check(row[0].xltype == xltypeNum && fabs(row[0].val.num - value) <= 1e-9 * fabs(value), "reference value");
    check(row[1].xltype == xltypeNum && fabs(row[1].val.num - expected) <= 1e-6 * expected + 1e-15, "reference std_dev");
    ++*checked;
}
/* Given a valid point and exact inputs, when each _U function without a row in the reference table runs,
 * then it gives value, std_dev 0 and note, and the values equal the plain C function (the replay of
 * the functions that the table does not hold). */
static void uncertain_exact_points(HMODULE module) {
    const struct { const char *name; double args[3]; int inputs, rows; } points[] = {
        {"b23_pressure", {700, 0, 0}, 1, 1},
        {"b23_temperature", {20, 0, 0}, 1, 1},
        {"region5_thermal_coefficients", {1, 1200, 0}, 2, 3},
        {"thermal_conductivity", {20, 620, 0}, 2, 1},
        {"thermal_conductivity_rho_t", {222, 647.35, 0}, 2, 1},
        {"dielectric_constant", {300, 997, 0}, 2, 1},
        {"refractive_index", {273.15, 999.84, 0.589}, 3, 1},
        {"region2_metastable", {1, 450, 0}, 2, 10}
    };
    for (size_t i = 0; i < sizeof points / sizeof points[0]; ++i) {
        double args[6] = {0};
        for (int j = 0; j < points[i].inputs; ++j) { args[j] = points[i].args[j]; }
        double expected[10] = {0}; int count = 0;
        int found = 0;
        for (size_t j = 0; j < sizeof references / sizeof references[0]; ++j) {
            if (strcmp(points[i].name, references[j].name) == 0) {
                found = 1; check(references[j].call(points[i].args, expected, &count) == 0, "exact point C call");
            }
        }
        check(found && count == points[i].rows, points[i].name);
        const XLOPER12 *got = call_u(module, points[i].name, args, points[i].inputs);
        check(got != NULL && got->xltype == xltypeMulti && got->val.array.columns == 3 &&
              got->val.array.rows == points[i].rows, "exact point shape");
        if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != points[i].rows) { continue; }
        for (int k = 0; k < count; ++k) {
            const XLOPER12 *row = got->val.array.lparray + (ptrdiff_t)3 * k;
            check(row[0].xltype == xltypeNum && fabs(row[0].val.num - expected[k]) <= 1e-12 * fabs(expected[k]), "exact point value");
            check(row[1].xltype == xltypeNum && row[1].val.num == 0, "exact point std_dev");
        }
        double negative[6] = {0};
        for (int j = 0; j < points[i].inputs; ++j) { negative[j] = args[j]; negative[points[i].inputs + j] = -1; }
        got = call_u(module, points[i].name, negative, points[i].inputs);
        check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum, "negative std_dev of a new function");
    }
}
static void uncertain_checks(HMODULE module) {
    uncertain_exact_points(module);
    FILE *input = fopen("tests/data/uncertain_reference.tsv", "r");
    check(input != NULL, "uncertain reference table required");
    unsigned checked = 0;
    char line[512];
    while (input != NULL && fgets(line, sizeof line, input) != NULL) {
        if (line[0] != '#' && line[0] != '\n') { reference_row(module, line, &checked); }
    }
    if (input != NULL) { check(fclose(input) == 0, "close uncertain reference"); }
    check(checked > 300, "uncertain reference rows");
    const double exact[] = {10, 500, 0, 0};
    const XLOPER12 *got = call_u(module, "state_pt", exact, 2);
    check(got != NULL && got->val.array.rows == 10 && got->val.array.lparray[1].val.num == 0, "exact inputs");
    check(got != NULL && got->val.array.lparray[2].xltype == xltypeStr && got->val.array.lparray[2].val.str[0] == 0, "empty note");
    const double edge[] = {273.17, 0.1};
    got = call_u(module, "saturation_pressure", edge, 1);
    check(got != NULL && note_is(&got->val.array.lparray[2], "near_limit"), "near_limit note");
    const double jump[] = {10, 1073.15, 0, 0.5};
    got = call_u(module, "state_pt", jump, 2);
    check(got != NULL && got->val.array.lparray[15].xltype == xltypeErr && got->val.array.lparray[15].val.err == xlerrNA &&
          got->val.array.lparray[16].val.err == xlerrNA && note_is(&got->val.array.lparray[17], "unavailable"), "unavailable row");
    const double bad[] = {300, -1};
    got = call_u(module, "saturation_pressure", bad, 1);
    check(got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum, "negative std_dev");
}
