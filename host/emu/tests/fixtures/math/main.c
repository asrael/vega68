#include "v68.h"

static volatile i32 divisor = 1000;
static volatile i64 dividend = -100000000000;
static volatile u32 quarter = 256;

int main(void) {
    u32 q = quarter;

    if (v68_divs(dividend, divisor) == -100000000 && v68_divs(-dividend, divisor) == 100000000)
        v68_puts("divs ok\n");

    if (v68_fsin(0) == 0 && v68_fsin(q) == 65536 && v68_fsin(q / 2) == 49152 &&
        v68_fsin(3 * q) == -65536 && v68_fsin(4 * q + 1) == v68_fsin(1))
        v68_puts("fsin ok\n");

    if (v68_fcos(0 * q) == 65536 && v68_fcos(q) == 0 && v68_fcos(2 * q) == -65536)
        v68_puts("fcos ok\n");

    if (v68_abs(-5) == 5 && v68_abs(5) == 5 && v68_min(-1, 2) == -1 && v68_max(-1, 2) == 2 &&
        v68_clamp(9, 0, 4) == 4 && v68_clamp(-9, 0, 4) == 0 && v68_clamp(3, 0, 4) == 3)
        v68_puts("range ok\n");

    if (v68_rand(1) == 270369 && v68_rand(270369) == 67634689 && v68_rand(67634689) == 2647435461)
        v68_puts("rand ok\n");

    return 0;
}
