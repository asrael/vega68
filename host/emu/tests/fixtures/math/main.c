#include "v68.h"

static volatile i32 divisor = 1000;
static volatile i64 dividend = -100000000000;
static volatile u32 quarter = 256;

void main(void) {
    u32 q = quarter;

    if (v68_divs(dividend, divisor) == -100000000 && v68_divs(-dividend, divisor) == 100000000)
        v68_puts("divs ok\n");

    if (v68_fsin(0) == 0 && v68_fsin(q) == 65536 && v68_fsin(q / 2) == 49152 &&
        v68_fsin(3 * q) == -65536 && v68_fsin(4 * q + 1) == v68_fsin(1))
        v68_puts("fsin ok\n");

    if (v68_fcos(0 * q) == 65536 && v68_fcos(q) == 0 && v68_fcos(2 * q) == -65536)
        v68_puts("fcos ok\n");

    *V68_DEBUG_PUTC = 0x04;
}
