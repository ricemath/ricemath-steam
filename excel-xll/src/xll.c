#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_steam.h"
#include "ricemath_steam_uncertain.h"
#include <string.h>
#include <stdint.h>
#include <windows.h> // IWYU pragma: keep
#include <minwindef.h>
#include <libloaderapi.h>

typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
static ExcelCallback callback;
/* Excel12v order differs from the host callback order. */
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback(fn, count, args, out);
}
static _Thread_local XLOPER12 result, cells[30];
static XLOPER12 *finish(int32_t code) {
    if (code != RM_STEAM_OK) {
        const int32_t kind = rm_steam_error_kind(code);
        result.xltype = xltypeErr;
        result.val.err = (kind == RM_STEAM_INVALID_INPUT || kind == RM_STEAM_NO_VALUE) ? xlerrNum : xlerrValue;
    }
    return &result;
}
static XLOPER12 *scalar1(int32_t (*fn)(double, double *, rm_steam_error_detail *), double first) {
    result.xltype = xltypeNum;
    return finish(fn(first, &result.val.num, NULL));
}
static XLOPER12 *scalar2(int32_t (*fn)(double, double, double *, rm_steam_error_detail *), double first, double second) {
    result.xltype = xltypeNum;
    return finish(fn(first, second, &result.val.num, NULL));
}
static XLOPER12 *scalar3(int32_t (*fn)(double, double, double, double *, rm_steam_error_detail *), double first, double second, double third) {
    result.xltype = xltypeNum;
    return finish(fn(first, second, third, &result.val.num, NULL));
}
static XLOPER12 *array_result(const double *values, int32_t count) {
    for (int32_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = count;
    return &result;
}
static XLOPER12 *state_result(const rm_steam_state *state, int32_t code) {
    if (code != RM_STEAM_OK) { return finish(code); }
    const double values[] = {state->p, state->t, state->rho, state->v, state->u,
                            state->h, state->s, state->cp, state->cv, state->w};
    return array_result(values, 10);
}
static XLOPER12 *state2(int32_t (*fn)(double, double, rm_steam_state *, rm_steam_error_detail *), double first, double second) {
    rm_steam_state state;
    const int32_t code = fn(first, second, &state, NULL);
    return state_result(&state, code);
}
static XLOPER12 *state1(int32_t (*fn)(double, rm_steam_state *, rm_steam_error_detail *), double first) {
    rm_steam_state state;
    const int32_t code = fn(first, &state, NULL);
    return state_result(&state, code);
}
static XLOPER12 *integer2(int32_t (*fn)(double, double, int32_t *, rm_steam_error_detail *), double first, double second) {
    int32_t value = 0;
    const int32_t code = fn(first, second, &value, NULL);
    result.xltype = xltypeNum; result.val.num = (double)value;
    return finish(code);
}
#define ARRAY_HELPER(count) \
    static XLOPER12 *array##count(int32_t (*fn)(double, double, double (*)[count], rm_steam_error_detail *), double first, double second) { \
        double values[count]; const int32_t code = fn(first, second, &values, NULL); \
        if (code != RM_STEAM_OK) { return finish(code); } \
        return array_result(values, count); }
ARRAY_HELPER(2)
ARRAY_HELPER(3)
ARRAY_HELPER(4)
#define U1(name) __declspec(dllexport) XLOPER12 *xll_##name(double first); \
    XLOPER12 *xll_##name(double first) { return scalar1(rm_steam_##name, first); }
#define U2(name) __declspec(dllexport) XLOPER12 *xll_##name(double first, double second); \
    XLOPER12 *xll_##name(double first, double second) { return scalar2(rm_steam_##name, first, second); }
#define U3(name) __declspec(dllexport) XLOPER12 *xll_##name(double first, double second, double third); \
    XLOPER12 *xll_##name(double first, double second, double third) { return scalar3(rm_steam_##name, first, second, third); }
#define S2(name) __declspec(dllexport) XLOPER12 *xll_##name(double first, double second); \
    XLOPER12 *xll_##name(double first, double second) { return state2(rm_steam_##name, first, second); }
#define S1(name) __declspec(dllexport) XLOPER12 *xll_##name(double first); \
    XLOPER12 *xll_##name(double first) { return state1(rm_steam_##name, first); }
#define I2(name) __declspec(dllexport) XLOPER12 *xll_##name(double first, double second); \
    XLOPER12 *xll_##name(double first, double second) { return integer2(rm_steam_##name, first, second); }
#define ARRAY_UDF(name, count) __declspec(dllexport) XLOPER12 *xll_##name(double first, double second); \
    XLOPER12 *xll_##name(double first, double second) { return array##count(rm_steam_##name, first, second); }
#define A2(name) ARRAY_UDF(name, 2)
#define A3(name) ARRAY_UDF(name, 3)
#define A4(name) ARRAY_UDF(name, 4)
#define UDF(name, id, shape, help) shape(name)
#include "udf_list.h"
#undef UDF
#define UDF(name, id, shape, help) {"xll_" #name, TYPE_##shape, "STEAM." #id, help},
#define UDFU(name, id, n, m, help) {"xll_" #name "_u", TYPE_N##n##U, "STEAM." #id "_U", help},
static const struct { const char *symbol, *type, *name, *help; } rows[] = {
#include "udf_list.h"
#include "udf_u_list.h"
#define MISC(name, id, type, help) {"xll_" #name, type, "STEAM." #id, help},
#include "misc_list.h"
#undef MISC
};
#undef UDF
#undef UDFU
/* Strings are bounded Pascal UTF-16, populated from our ASCII metadata. */
static int text(XLOPER12 *value, XCHAR buffer[256], const char *source) {
    const uint64_t length = strlen(source);
    if (length > 255) { return 0; }
    buffer[0] = (XCHAR)length;
    for (uint64_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = buffer; return 1;
}
#include "misc.h"
/* The uncertain form: one row for each output (value, std_dev, note). The note cell is empty or has
 * the text of the note. An unavailable output has #N/A in the first two cells and the reason text. */
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *,
                                int32_t *, double *, rm_steam_error_detail *);
static _Thread_local XCHAR note_text[10][256];
static XLOPER12 *uncertain(propagate_fn fn, int32_t inputs, int32_t outputs, const double *args) {
    double values[10] = {0};
    double deviations[10] = {0};
    int32_t notes[10] = {0};
    const int32_t code = fn(args, args + inputs, NULL, values, deviations, notes, NULL, NULL);
    if (code != RM_STEAM_OK) {
        result.xltype = xltypeErr;
        result.val.err = rm_steam_error_kind(code) == RM_STEAM_INVALID_STD_DEV ? xlerrNum : finish(code)->val.err;
        return &result;
    }
    for (int32_t k = 0; k < outputs; ++k) {
        XLOPER12 *row = cells + (ptrdiff_t)3 * k;
        const int32_t note = notes[k];
        if ((note & 255) == RM_STEAM_NOTE_UNAVAILABLE) {
            row[0].xltype = xltypeErr; row[0].val.err = xlerrNA;
            row[1].xltype = xltypeErr; row[1].val.err = xlerrNA;
        } else {
            row[0].xltype = xltypeNum; row[0].val.num = values[k];
            row[1].xltype = xltypeNum; row[1].val.num = deviations[k];
        }
        if (text(&row[2], note_text[k], note == 0 ? "" : rm_steam_note_text(note)) == 0) { row[2].xltype = xltypeNil; }
    }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = outputs; result.val.array.columns = 3;
    return &result;
}
#define UN1(name, m) __declspec(dllexport) XLOPER12 *xll_##name##_u(double a, double sa); \
    XLOPER12 *xll_##name##_u(double a, double sa) { const double v[] = {a, sa}; return uncertain(rm_steam_##name##_propagate, 1, m, v); }
#define UN2(name, m) __declspec(dllexport) XLOPER12 *xll_##name##_u(double a, double b, double sa, double sb); \
    XLOPER12 *xll_##name##_u(double a, double b, double sa, double sb) { const double v[] = {a, b, sa, sb}; return uncertain(rm_steam_##name##_propagate, 2, m, v); }
#define UN3(name, m) __declspec(dllexport) XLOPER12 *xll_##name##_u(double a, double b, double c, double sa, double sb, double sc); \
    XLOPER12 *xll_##name##_u(double a, double b, double c, double sa, double sb, double sc) { const double v[] = {a, b, c, sa, sb, sc}; return uncertain(rm_steam_##name##_propagate, 3, m, v); }
#define UDFU(name, id, n, m, help) UN##n(name, m)
#include "udf_u_list.h"
#undef UDFU
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (address == NULL) { return 0; }
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    XLOPER12 module = {0};
    XLOPER12 registered = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (uint64_t i = 0; i < sizeof rows / sizeof rows[0] && ok != 0; ++i) {
        XLOPER12 values[9] = {0};
        XCHAR buffers[9][256];
        const char *texts[] = {rows[i].symbol, rows[i].type, rows[i].name,
                               "", NULL, "ricemath steam", "", "", rows[i].help};
        XLOPER12 *args[10] = {&module};
        for (uint64_t j = 0; j < 9; ++j) {
            args[j + 1] = &values[j];
            if (texts[j] != NULL) { ok = text(&values[j], buffers[j], texts[j]); }
            else { values[j].xltype = xltypeNum; values[j].val.num = 1; }
            if (ok == 0) { break; }
        }
        if (ok != 0) {
            ok = excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
        }
    }
    XLOPER12 *release[] = {&module};
    if (excel12v(xlFree, NULL, 1, release) != xlretSuccess) { ok = 0; }
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1) {
        (void)text(&result, name, "ricemath steam"); return &result;
    }
    return finish(RM_STEAM_UNKNOWN_ERROR);
}
