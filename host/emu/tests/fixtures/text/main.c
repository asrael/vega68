#include "v68.h"

int main(void) {
    char buf[12];

    V68_PALETTE[1] = 0xFF0000;
    V68_PALETTE[2] = 0x00FF00;
    v68_canvas(0, 1);
    v68_text(8, 8, "A\x7F\nH", 1, 1);
    v68_text(100, 50, v68_itoa(-42, buf), 3, 2);

    v68_puts(v68_itoa(0, buf));
    v68_puts(" ");
    v68_puts(v68_itoa(12345, buf));
    v68_puts(" ");
    v68_puts(v68_itoa(-2147483647 - 1, buf));
    v68_puts("\n");

    return 0;
}
