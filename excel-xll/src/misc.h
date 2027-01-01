/* Worksheet adapters for catalogue metadata and property lookup. */
#include "ricemath_steam_bulk.h"
#include <math.h>
/* Names in the C API are bounded ASCII; reject embedded NUL and non-ASCII UTF-16. */
static int ascii_name(const XLOPER12 *value, char buffer[256]) {
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL) { return 0; }
    const size_t length = value->val.str[0];
    if (length > 255) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        const XCHAR ch = value->val.str[i + 1];
        if (ch == 0 || ch > 127) { return 0; }
        buffer[i] = (char)ch;
    }
    buffer[length] = '\0'; return 1;
}
static int code_arg(const XLOPER12 *value, int32_t *out) {
    if (value == NULL || value->xltype != xltypeNum) { return 0; }
    const double number = value->val.num;
    if (!(number >= 0 && number <= INT32_MAX) || trunc(number) != number) { return 0; }
    *out = (int32_t)number; return 1;
}
static XLOPER12 *misc_invalid(void) {
    result.xltype = xltypeErr; result.val.err = xlerrValue; return &result;
}
__declspec(dllexport) XLOPER12 *xll_version(void);
XLOPER12 *xll_version(void) {
    static _Thread_local XCHAR buffer[256];
    if (text(&result, buffer, rm_steam_version()) == 0) { return misc_invalid(); }
    return &result;
}
__declspec(dllexport) XLOPER12 *xll_function_count(void);
XLOPER12 *xll_function_count(void) {
    result.xltype = xltypeNum; result.val.num = rm_steam_function_count(); return &result;
}
__declspec(dllexport) XLOPER12 *xll_function_id(const XLOPER12 *name);
XLOPER12 *xll_function_id(const XLOPER12 *name) {
    char buffer[256];
    if (ascii_name(name, buffer) == 0) { return misc_invalid(); }
    const int32_t id = rm_steam_function_id(buffer);
    if (id < 0) { return misc_invalid(); }
    result.xltype = xltypeNum; result.val.num = id; return &result;
}
__declspec(dllexport) XLOPER12 *xll_function_shape(const XLOPER12 *function);
XLOPER12 *xll_function_shape(const XLOPER12 *function) {
    int32_t id = 0; size_t inputs = 0; size_t outputs = 0;
    if (code_arg(function, &id) == 0 || rm_steam_function_shape(id, &inputs, &outputs) != 0) { return misc_invalid(); }
    const double shape[] = {(double)inputs, (double)outputs}; return array_result(shape, 2);
}
__declspec(dllexport) XLOPER12 *xll_property(const XLOPER12 *output, const XLOPER12 *input1, const XLOPER12 *value1, const XLOPER12 *input2, const XLOPER12 *value2);
XLOPER12 *xll_property(const XLOPER12 *output, const XLOPER12 *input1, const XLOPER12 *value1, const XLOPER12 *input2, const XLOPER12 *value2) {
    int32_t out = 0; int32_t first = 0; int32_t second = 0;
    if (code_arg(output, &out) == 0 || code_arg(input1, &first) == 0 || code_arg(input2, &second) == 0 ||
        value1 == NULL || value2 == NULL || value1->xltype != xltypeNum || value2->xltype != xltypeNum) { return misc_invalid(); }
    result.xltype = xltypeNum;
    return finish(rm_steam_property(out, first, value1->val.num, second, value2->val.num, &result.val.num, NULL));
}
__declspec(dllexport) XLOPER12 *xll_property_text(const XLOPER12 *output, const XLOPER12 *input1, const XLOPER12 *value1, const XLOPER12 *input2, const XLOPER12 *value2);
XLOPER12 *xll_property_text(const XLOPER12 *output, const XLOPER12 *input1, const XLOPER12 *value1, const XLOPER12 *input2, const XLOPER12 *value2) {
    char out[256]; char first[256]; char second[256];
    if (ascii_name(output, out) == 0 || ascii_name(input1, first) == 0 || ascii_name(input2, second) == 0 ||
        value1 == NULL || value2 == NULL || value1->xltype != xltypeNum || value2->xltype != xltypeNum) { return misc_invalid(); }
    result.xltype = xltypeNum;
    return finish(rm_steam_property_text(out, first, value1->val.num, second, value2->val.num, &result.val.num, NULL));
}
