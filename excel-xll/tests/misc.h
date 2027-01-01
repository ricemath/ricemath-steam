/* Given worksheet arguments, metadata and property calls preserve the C ABI results. */
#include "ricemath_steam_bulk.h"
static XLOPER12 *misc_text(XLOPER12 *value, XCHAR buffer[256], const char *source) {
    const size_t length = strlen(source);
    check(length <= 255, "test text length");
    buffer[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)source[i]; }
    value->xltype = xltypeStr; value->val.str = buffer; return value;
}
static const XLOPER12 *misc_call(HMODULE module, const char *name, const XLOPER12 *args, int count) {
    FARPROC address = GetProcAddress(module, name);
    XLOPER12 *(*zero)(void) = NULL;
    XLOPER12 *(*one)(const XLOPER12 *) = NULL;
    XLOPER12 *(*five)(const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *) = NULL;
    check(address != NULL, name);
    if (address == NULL) { return NULL; }
    if (count == 0) { memcpy((void *)&zero, (const void *)&address, sizeof zero); return zero(); }
    if (count == 1) { memcpy((void *)&one, (const void *)&address, sizeof one); return one(args); }
    memcpy((void *)&five, (const void *)&address, sizeof five); return five(args, args + 1, args + 2, args + 3, args + 4);
}
static void misc_error(const XLOPER12 *got, int32_t error) {
    check(got != NULL && got->xltype == xltypeErr && got->val.err == error, "misc worksheet error");
}
static void misc_metadata(HMODULE module) {
    const XLOPER12 *got = misc_call(module, "xll_version", NULL, 0);
    check(got != NULL && equal_text(got, rm_steam_version()), "version matches C");
    got = misc_call(module, "xll_function_count", NULL, 0);
    check(got != NULL && got->xltype == xltypeNum && got->val.num == rm_steam_function_count(), "function count matches C");
    XLOPER12 arg = {0}; XCHAR buffer[256];
    (void)misc_text(&arg, buffer, "region1");
    got = misc_call(module, "xll_function_id", &arg, 1);
    check(got != NULL && got->xltype == xltypeNum && got->val.num == rm_steam_function_id("region1"), "function id matches C");
    (void)misc_text(&arg, buffer, "unknown");
    misc_error(misc_call(module, "xll_function_id", &arg, 1), xlerrValue);
    for (int32_t id = 0; id < rm_steam_function_count(); ++id) {
        size_t inputs = 0; size_t outputs = 0;
        check(rm_steam_function_shape(id, &inputs, &outputs) == 0, "C shape");
        arg.xltype = xltypeNum; arg.val.num = id;
        const double expected[] = {(double)inputs, (double)outputs};
        check(same_result(misc_call(module, "xll_function_shape", &arg, 1), expected, 2, 0), "shape matches C");
    }
    const double bad[] = {-1, 0.5, 2147483648.0, (double)NAN, (double)INFINITY};
    for (size_t i = 0; i < sizeof bad / sizeof bad[0]; ++i) {
        arg.val.num = bad[i];
        misc_error(misc_call(module, "xll_function_shape", &arg, 1), xlerrValue);
    }
    arg.xltype = xltypeNum; arg.val.num = rm_steam_function_count();
    misc_error(misc_call(module, "xll_function_shape", &arg, 1), xlerrValue);
    (void)misc_text(&arg, buffer, "region1");
    XCHAR embedded[2] = {1, 0};
    arg.val.str = embedded;
    misc_error(misc_call(module, "xll_function_id", &arg, 1), xlerrValue);
    XCHAR non_ascii[2] = {1, 0x100};
    arg.val.str = non_ascii;
    misc_error(misc_call(module, "xll_function_id", &arg, 1), xlerrValue);
    XCHAR oversized[1] = {256};
    arg.val.str = oversized;
    misc_error(misc_call(module, "xll_function_id", &arg, 1), xlerrValue);
    arg.val.str = NULL;
    misc_error(misc_call(module, "xll_function_id", &arg, 1), xlerrValue);
    arg.xltype = xltypeNil;
    misc_error(misc_call(module, "xll_function_id", &arg, 1), xlerrValue);
}
/* Replay the generated compatibility rows, with the same inputs as the plain API. */
static void misc_properties(HMODULE module) {
    FILE *input = fopen("tests/data/plain_api.txt", "r");
    check(input != NULL, "plain API replay data");
    if (input == NULL) { return; }
    const double pressure[] = {10, 3, 0.1}; const double temperature[] = {700, 300, 500};
    char line[2048]; char name[64]; char raw[64]; char index_text[64]; unsigned replayed = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        if (sscanf(line, "bits by_name::%63s f64 %63s %63s", name, index_text, raw) != 3 ||
            (strcmp(name, "property") != 0 && strcmp(name, "property_text") != 0)) { continue; }
        const unsigned index = decimal(index_text);
        check(index < 3, "property replay index");
        if (index >= 3) { continue; }
        double expected = 0;
        check(hex_values(raw, &expected, 1) == 1, "property replay bits");
        XLOPER12 args[5] = {0}; XCHAR strings[3][256];
        for (size_t j = 0; j < 5; ++j) { args[j].xltype = xltypeNum; }
        args[0].val.num = 5; args[1].val.num = 1;
        args[2].val.num = pressure[index]; args[3].val.num = 0; args[4].val.num = temperature[index];
        const char *symbol = "xll_property";
        if (strcmp(name, "property_text") == 0) {
            symbol = "xll_property_text";
            (void)misc_text(args, strings[0], "density"); (void)misc_text(args + 1, strings[1], "p");
            (void)misc_text(args + 3, strings[2], "t");
        }
        check(same_result(misc_call(module, symbol, args, 5), &expected, 1, 0), "property replay result");
        args[2].val.num = -1;
        misc_error(misc_call(module, symbol, args, 5), xlerrNum);
        args[2].val.num = pressure[index]; args[4].val.num = 1;
        misc_error(misc_call(module, symbol, args, 5), xlerrValue);
        args[0].xltype = xltypeNil;
        misc_error(misc_call(module, symbol, args, 5), xlerrValue);
        ++replayed;
    }
    check(ferror(input) == 0 && fclose(input) == 0, "close property replay");
    check(replayed == 6, "all property replay rows");
    (void)printf("XLL property replay: %u rows\n", replayed);
}
