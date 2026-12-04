#include "xll_abi.h"
#include "ricemath_steam.h"
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>

#define UDF(name, id, shape, help) {"xll_" #name, "STEAM." #id, TYPE_##shape, help},
static const struct { const char *symbol, *name, *type, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]];
static int failures, frees, reject_registration;
static void check(int ok, const char *what) {
    if (!ok) { ++failures; (void)fprintf(stderr, "FAIL: %s\n", what); }
}
static int equal_text(const XLOPER12 *value, const char *text) {
    const uint64_t length = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL ||
        value->val.str[0] != length) { return 0; }
    for (uint64_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR filename[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = filename; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count >= 1) { *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 10) { check(0, "callback arguments"); return 1; }
    for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (!equal_text(args[1], rows[i].symbol)) { continue; }
        ++seen[i];
        check(equal_text(args[2], rows[i].type), "type text");
        check(equal_text(args[3], rows[i].name), "Excel name");
        check(equal_text(args[6], "ricemath steam"), "category");
        check(equal_text(args[9], rows[i].help), "help");
        result->xltype = xltypeNum; result->val.num = (double)(i + 1);
        return reject_registration ? 1 : xlretSuccess;
    }
    check(0, "unknown registration"); return 1;
}
static uint64_t bits(double value) {
    uint64_t raw = 0;
    memcpy(&raw, &value, sizeof raw); return raw;
}
static void scalar(HMODULE module, const char *name, double first, double second,
                   double expected, int unary) {
    FARPROC address = GetProcAddress(module, name);
    XLOPER12 *(*one)(double) = NULL;
    XLOPER12 *(*two)(double, double) = NULL;
    check(address != NULL, name);
    if (address == NULL) { return; }
    const XLOPER12 *result = NULL;
    if (unary != 0) { memcpy((void *)&one, (const void *)&address, sizeof one); result = one(first); }
    else { memcpy((void *)&two, (const void *)&address, sizeof two); result = two(first, second); }
    check(result->xltype == xltypeNum && bits(result->val.num) == bits(expected), name);
    result = unary != 0 ? one(-1.0) : two(-1.0, second);
    check(result->xltype == xltypeErr && result->val.err == xlerrNum, "invalid scalar");
    result = unary != 0 ? one(1.0) : two(first, 1.0);
    check(result->xltype == xltypeErr && result->val.err == xlerrValue, "out-of-range scalar");
}
static void check_state(HMODULE module) {
    FARPROC address = GetProcAddress(module, "xll_region1");
    XLOPER12 *(*state)(double, double) = NULL;
    check(address != NULL, "region1 export");
    if (address != NULL) {
        memcpy((void *)&state, (const void *)&address, sizeof state);
        rm_steam_state reference;
        check(rm_steam_region1(3, 300, &reference, NULL) == 0, "C state");
        const double values[] = {reference.p, reference.t, reference.rho, reference.v, reference.u,
                                reference.h, reference.s, reference.cp, reference.cv, reference.w};
        const XLOPER12 *result = state(3, 300);
        check(result->xltype == xltypeMulti && result->val.array.rows == 1 &&
              result->val.array.columns == 10, "state shape");
        if (result->xltype == xltypeMulti && result->val.array.lparray != NULL &&
            result->val.array.rows == 1 && result->val.array.columns == 10) {
            for (uint64_t i = 0; i < 10; ++i) {
                check(result->val.array.lparray[i].xltype == xltypeNum &&
                      bits(result->val.array.lparray[i].val.num) == bits(values[i]), "state bits");
            }
        }
        result = state(-1, 300);
        check(result->xltype == xltypeErr && result->val.err == xlerrNum, "invalid state");
    }
}
static void lifecycle(HMODULE module) {
    FARPROC address = GetProcAddress(module, "xlAutoClose");
    int (WINAPI *close_addin)(void) = NULL;
    check(address != NULL, "xlAutoClose");
    if (address != NULL) { memcpy((void *)&close_addin, (const void *)&address, sizeof close_addin); check(close_addin() == 1, "close"); }
    address = GetProcAddress(module, "xlAddInManagerInfo12");
    XLOPER12 * (WINAPI *info)(const XLOPER12 *) = NULL;
    check(address != NULL, "manager export");
    if (address != NULL) {
        memcpy((void *)&info, (const void *)&address, sizeof info);
        const XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
        check(equal_text(info(&action), "ricemath steam"), "manager name");
        const XLOPER12 *bad = info(NULL);
        check(bad->xltype == xltypeErr && bad->val.err == xlerrValue, "manager error");
    }
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): The replay shares harness checks in the gate's single translation unit.
#include "docs.c" // NOLINT(bugprone-suspicious-include): The document check shares harness checks in the gate's single translation unit.
int main(int argc, char **argv) {
    check(argc >= 2, "XLL path required");
    if (argc < 2) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    check(module != NULL, "LoadLibraryW");
    if (module == NULL) { return 1; }
    FARPROC address = GetProcAddress(module, "xlAutoOpen");
    int (WINAPI *open_addin)(void) = NULL;
    check(address != NULL, "xlAutoOpen");
    if (address == NULL) { return 1; }
    memcpy((void *)&open_addin, (const void *)&address, sizeof open_addin);
    check(open_addin() == 1, "open");
    for (uint64_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(seen[i] == 1, "registered once"); }
    check(frees == 1, "name freed");
    docs(module);
    coverage();
    replay(module, argc >= 3 ? argv[2] : NULL);
    double expected = 0;
    check(rm_steam_b23_pressure(700, &expected, NULL) == 0, "C pressure");
    scalar(module, "xll_b23_pressure", 700, 0, expected, 1);
    check(rm_steam_b23_temperature(20, &expected, NULL) == 0, "C temperature");
    scalar(module, "xll_b23_temperature", 20, 0, expected, 1);
    check(rm_steam_thermal_conductivity_background(1000, 300, &expected, NULL) == 0, "C conductivity");
    scalar(module, "xll_thermal_conductivity_background", 1000, 300, expected, 0);
    check_state(module);
    reject_registration = 1;
    check(open_addin() == 0, "registration failure");
    check(frees == 2, "name freed after registration failure");
    lifecycle(module);
    check(FreeLibrary(module) != 0, "unload");
    (void)printf("XLL harness: %d failures, %lu UDFs checked\n", failures, (unsigned long)(sizeof rows / sizeof rows[0]));
    return failures == 0 ? 0 : 1;
}
