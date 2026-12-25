#ifndef RICEMATH_STEAM_XLL_ABI_H
#define RICEMATH_STEAM_XLL_ABI_H
/* Own interoperability declarations; supports 64-bit Windows only. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error "The XLL requires 64-bit Windows"
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t xbool;
        struct { struct XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
} XLOPER12;
/* The full reference union occupies 24 bytes. A four-byte tag follows;
 * eight-byte union alignment rounds the total from 28 to 32 bytes. */
_Static_assert(sizeof(void *) == 8 && sizeof(XCHAR) == 2, "Windows x64 types");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 tag");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeBool = 4, xltypeErr = 16,
       xltypeMulti = 64, xltypeMissing = 128, xltypeNil = 256,
       xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000,
       xlerrValue = 15, xlerrNum = 36, xlerrNA = 42, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
#define TYPE_U1 "QB$"
#define TYPE_U2 "QBB$"
#define TYPE_U3 "QBBB$"
#define TYPE_S2 "QBB$"
#define TYPE_N1U "QBB$"
#define TYPE_N2U "QBBBB$"
#define TYPE_N3U "QBBBBBB$"
#endif
