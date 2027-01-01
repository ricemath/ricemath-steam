/* Included by harness.c so the existing gate compiles and checks this replay. */
#include <stdlib.h>
#include <errno.h>
#include <limits.h>

/* Each successful fixture call is also checked against the C ABI. */
#define REF_U1(name) code = rm_steam_##name(args[0], values, NULL); *count = 1;
#define REF_U3(name) code = rm_steam_##name(args[0], args[1], args[2], values, NULL); *count = 1;
#define REF_U2(name) code = rm_steam_##name(args[0], args[1], values, NULL); *count = 1;
#define REF_I2(name) int32_t region = 0; code = rm_steam_##name(args[0], args[1], &region, NULL); values[0] = (double)region; *count = 1;
#define REF_S1(name) rm_steam_state state = {0}; code = rm_steam_##name(args[0], &state, NULL); REF_STATE
#define REF_S2(name) rm_steam_state state = {0}; code = rm_steam_##name(args[0], args[1], &state, NULL); REF_STATE
#define REF_STATE const double flat[] = {state.p, state.t, state.rho, state.v, state.u, state.h, state.s, state.cp, state.cv, state.w}; memcpy(values, flat, sizeof flat); *count = 10;
#define REF_A(name, size) double array[size] = {0}; code = rm_steam_##name(args[0], args[1], &array, NULL); memcpy(values, array, sizeof array); *count = size;
#define REF_A2(name) REF_A(name, 2)
#define REF_A3(name) REF_A(name, 3)
#define REF_A4(name) REF_A(name, 4)
#define UDF(name, id, shape, help) static int reference_##name(const double *args, double *values, int *count) { int code = 0; REF_##shape(name) return code; }
#include "udf_list.h"
#undef UDF
#define UDF(name, id, shape, help) {#name, reference_##name},
static const struct { const char *name; int (*call)(const double *, double *, int *); } references[] = {
#include "udf_list.h"
};
#undef UDF
static int c_bits(const char *name, const double *args, const double *expected, int count) {
    for (uint64_t i = 0; i < sizeof references / sizeof references[0]; ++i) {
        if (strcmp(name, references[i].name) != 0) { continue; }
        double values[10] = {0}; int length = 0;
        if (references[i].call(args, values, &length) != 0 || length != count) { return 0; }
        for (int j = 0; j < count; ++j) { if (bits(values[j]) != bits(expected[j])) { return 0; } }
        return 1;
    }
    return 0;
}
/* Stable function numbers in the native fixture_results protocol, independent of UDF rows. */
static const char *const functions[] = {
    "b23_pressure", "b23_temperature", "thermal_conductivity_background", "region1",
    "region2", "saturation_pressure", "saturation_pressure_slope", "saturation_temperature_slope",
    "vaporization_enthalpy", "saturation_temperature", "region3", "region3_pt",
    "saturated_liquid_region3", "saturated_vapor_region3", "region5", "region5_thermal_coefficients",
    "region5_ph", "region5_ps", "region_of", "state_pt", "saturated_liquid", "saturated_vapor",
    "state_ph", "state_ps", "thermal_coefficients_pt", "quality_ph", "quality_ps",
    "wet_properties_px", "surface_tension", "viscosity"
};
static void coverage(void) {
    FILE *header = fopen("capi/include/ricemath_steam.h", "r");
    check(header != NULL, "C export header required");
    if (header == NULL) { return; }
    char line[1024];
    char name[128];
    while (fgets(line, sizeof line, header) != NULL) {
        if (sscanf(line, "int32_t rm_steam_%127[^ (]", name) != 1 ||
            strstr(name, "_f32") != NULL || strstr(name, "_ratio") != NULL ||
            strstr(name, "_i64") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        int found = 0;
        for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
            if (strcmp(rows[i].symbol + 4, name) == 0) { found = 1; }
        }
        if (!found) { (void)fprintf(stderr, "Missing UDF: rm_steam_%s\n", name); }
        check(found, name);
    }
    check(ferror(header) == 0, "read C export header");
    check(fclose(header) == 0, "close C export header");
}
static int hex_values(const char *text, double *values, unsigned capacity) {
    if (strcmp(text, "-") == 0) { return 0; }
    unsigned count = 0;
    const char *cursor = text;
    while (*cursor != '\0') {
        if (count == capacity || strspn(cursor, "0123456789abcdefABCDEF") != 16) { return -1; }
        char *end = NULL;
        errno = 0;
        const uint64_t raw = strtoull(cursor, &end, 16);
        if (errno != 0 || end == cursor) { return -1; }
        memcpy(&values[count], &raw, sizeof raw); ++count;
        if (*end == '\0') { break; }
        if (*end != ',' || end[1] == '\0') { return -1; }
        cursor = end + 1;
    }
    return (int)count;
}
static const XLOPER12 *invoke(HMODULE module, const char *name, const double *args, int count) {
    char symbol[128];
    if (snprintf(symbol, sizeof symbol, "xll_%s", name) < 0) { return NULL; }
    FARPROC address = GetProcAddress(module, symbol);
    if (address == NULL) { return NULL; }
    XLOPER12 *(*one)(double) = NULL;
    XLOPER12 *(*two)(double, double) = NULL;
    XLOPER12 *(*three)(double, double, double) = NULL;
    if (count == 3) { memcpy((void *)&three, (const void *)&address, sizeof three); return three(args[0], args[1], args[2]); }
    if (count == 1) { memcpy((void *)&one, (const void *)&address, sizeof one); return one(args[0]); }
    if (count == 2) { memcpy((void *)&two, (const void *)&address, sizeof two); return two(args[0], args[1]); }
    return NULL;
}
static int same_result(const XLOPER12 *got, const double *expected, int count, int code) {
    if (got == NULL) { return 0; }
    if (code != 0) {
        const int kind = rm_steam_error_kind(code);
        const int error = kind == RM_STEAM_INVALID_INPUT || kind == RM_STEAM_NO_VALUE ? xlerrNum : xlerrValue;
        return count == 0 && got->xltype == xltypeErr && got->val.err == error;
    }
    if (count == 1) { return got->xltype == xltypeNum && bits(got->val.num) == bits(expected[0]); }
    if (count < 1 || got->xltype != xltypeMulti || got->val.array.rows != 1 ||
        got->val.array.columns != count || got->val.array.lparray == NULL) { return 0; }
    for (int i = 0; i < count; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || bits(cell->val.num) != bits(expected[i])) { return 0; }
    }
    return 1;
}
static int registered(const char *name) {
    for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (strcmp(rows[i].symbol + 4, name) == 0) { return 1; }
    }
    return 0;
}
static unsigned decimal(const char *text) {
    char *end = NULL;
    errno = 0;
    const unsigned long value = strtoul(text, &end, 10);
    if (errno != 0 || end == text || *end != '\0' || value > INT_MAX || *text == '-') { return UINT_MAX; }
    return (unsigned)value;
}
static int fields_of(char *line, char **fields) {
    line[strcspn(line, "\r\n")] = '\0';
    for (int i = 0; i < 8; ++i) {
        fields[i] = line;
        char *tab = strchr(line, '\t');
        if (i == 7) { return tab == NULL; }
        if (tab == NULL) { return 0; }
        *tab = '\0'; line = tab + 1;
    }
    return 0;
}
struct ReplayCounts { unsigned replayed, skipped, differences, valid[30]; };
static void replay_parser_checks(void) {
    double values[2] = {0};
    check(hex_values("-", values, 2) == 0, "absent values");
    check(hex_values("8000000000000000,7ff0000000000000", values, 2) == 2 &&
          bits(values[0]) == UINT64_C(0x8000000000000000), "hex bits preserve negative zero");
    check(hex_values("xyz", values, 2) == -1, "reject invalid hex");
    check(hex_values("0000000000000000,", values, 2) == -1, "reject missing hex");
    check(hex_values("0000000000000000", values, 0) == -1, "reject excess values");
    check(decimal("-1") == UINT_MAX && decimal("999999999999999999999999") == UINT_MAX,
          "reject invalid decimal");
}
static void replay_line(HMODULE module, char *line, struct ReplayCounts *counts) {
    char *fields[8];
    if (!fields_of(line, fields) || strcmp(fields[0], "R") != 0) { check(0, "malformed results row"); return; }
    const unsigned number = decimal(fields[2]);
    const unsigned status = decimal(fields[6]);
    if (number >= sizeof functions / sizeof functions[0] || status == UINT_MAX) { check(0, "bad function or status"); return; }
    if (strcmp(fields[1], "f32") == 0) { return; }
    if (strcmp(fields[1], "f64") != 0) { check(0, "bad precision"); return; }
    const char *name = functions[number];
    if (!registered(name)) { ++counts->skipped; return; }
    double args[3] = {0};
    double values[10] = {0};
    const int argc = hex_values(fields[4], args, 3);
    const int count = hex_values(fields[5], values, 10);
    const int code = (int)status;
    const XLOPER12 *got = invoke(module, name, args, argc);
    ++counts->replayed;
    if (count < 0 || !same_result(got, values, count, code)) {
        if (counts->differences < 10) { (void)fprintf(stderr, "Replay difference: %s %s status %d\n", fields[3], name, code); }
        ++counts->differences; return;
    }
    if (code == 0) { check(c_bits(name, args, values, count), name); ++counts->valid[number]; }
}
static void replay(HMODULE module, const char *filename) {
    replay_parser_checks();
    FILE *input = filename == NULL ? NULL : fopen(filename, "r");
    check(input != NULL, "results file required");
    if (input == NULL) { return; }
    unsigned total = 0;
    unsigned end = UINT_MAX;
    struct ReplayCounts counts = {0};
    char line[2048];
    while (fgets(line, sizeof line, input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            line[strcspn(line, "\r\n")] = '\0'; end = decimal(line + 4); break;
        }
        ++total; replay_line(module, line, &counts);
    }
    check(fgetc(input) == EOF && ferror(input) == 0, "read complete results");
    check(fclose(input) == 0, "close results");
    check(total != 0 && end == total, "END count");
    check(counts.differences == 0, "replay bits and mapped errors");
    for (uint64_t i = 0; i < sizeof functions / sizeof functions[0]; ++i) {
        if (registered(functions[i])) { check(counts.valid[i] != 0, functions[i]); }
    }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences (%u total lines)\n",
                 counts.replayed, counts.skipped, counts.differences, total);
}
