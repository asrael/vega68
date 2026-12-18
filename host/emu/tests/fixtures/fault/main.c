#include "v68.h"

static void on_vblank(void) {
    *V68_DEBUG_PUTC = '!';
}

void main(void) {
    v68_vblank_enable(on_vblank);
    v68_puts("pre\n");

    __asm__ volatile(".word 0x4afc");

    v68_puts("post\n");
}
