#include "v68.h"

int main(void) {
    V68_PALETTE[0] = 0x102040;
    V68_PALETTE[1] = 0xFFFFFF;

    v68_canvas(0, 1);
    v68_text(112, 88, "HELLO VEGA68", 1, 1);
    v68_vblank_enable(0);

    while (true)
        v68_vsync();
}
