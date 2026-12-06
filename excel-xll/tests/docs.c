/* Given the XLL exports, compare their example output and registered ids with the guide. */
/* This file is included by harness.c, which defines XLL_HARNESS_UNIT; alone it is a complete unit. */
#include "xll_abi.h"
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#ifndef XLL_HARNESS_UNIT
#define UDF(name, id, shape, help) {"xll_" #name, "STEAM." #id, TYPE_##shape, help},
static const struct { const char *symbol, *name, *type, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static void check(int ok, const char *what) { if (ok == 0) { (void)fprintf(stderr, "FAIL: %s\n", what); } }
static const XLOPER12 *invoke(HMODULE module, const char *name, const double *args, int count) {
    static const XLOPER12 none = {{0}, 0};
    (void)module; (void)name; (void)args; (void)count;
    return &none;
}
void docs_alone(HMODULE module);
#endif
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
        const double args[] = {examples[i].first, examples[i].second};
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
#ifndef XLL_HARNESS_UNIT
void docs_alone(HMODULE module) { docs(module); }
#endif
