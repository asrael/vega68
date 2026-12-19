#include "v68.h"

int main(void) {
    v68_vblank_enable(0);

    v68_puts("ok\n");

    while (true)
        v68_vsync();
}
