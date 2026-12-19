#include "v68.h"

static void on_vblank(void) {
    *V68_DEBUG_PUTC = '!';
}

int main(void) {
    v68_vblank_enable(on_vblank);

    return 7;
}
