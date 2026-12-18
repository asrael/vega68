#include "v68.h"

void main(void) {
    v68_vblank_enable(0);

    v68_puts("ok\n");
    *V68_DEBUG_PUTC = 0x04;

    while (true)
        v68_wait_vblank();
}
