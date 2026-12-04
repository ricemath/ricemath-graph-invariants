/* Own interface declarations, 64-bit Windows only. No SDK header is used.
 * XLOPER12: union storage 24 bytes (single-reference payload: 2 + 16,
 * rounded to 8-byte alignment), DWORD type at 24, tail padding to 32. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(void *) == 8, "64-bit pointers");
_Static_assert(sizeof(XLOPER12) == 32, "Excel 12 operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel 12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (__stdcall *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int xlAutoOpen(void);
__declspec(dllexport) int xlAutoClose(void);
__declspec(dllexport) XLOPER12 *xlAddInManagerInfo12(const XLOPER12 *action);
#endif
