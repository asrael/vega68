#include "v68.h"

static void on_line(u16 line) {
    (void)line;
}

static void on_vblank(void) {}

void main(void) {
    u8 n = V68_VRAM[0];

    V68_VRAM[0] = n + 1;
    v68_puts("boot\n");

    if (n < 2) {
        v68_vblank_enable(on_vblank);
        v68_hblank_enable(0, 0, on_line);
        v68_mode(V68_MODE_HI);

        v68_reset();
    }

    v68_puts("ok\n");
    *V68_DEBUG_PUTC = 0x04;
}
