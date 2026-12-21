#include "v68.h"

static void fail(const char *what, u8 i) {
    char buf[12];

    v68_puts(what);
    v68_puts(v68_itoa(i, buf));
    v68_puts("\n");
}

static bool same(const V68_Patch *a, const V68_Patch *b) {
    return a->op[0][0] == b->op[0][0] && a->op[1][0] == b->op[1][0] &&
           a->op[2][0] == b->op[2][0] && a->op[3][0] == b->op[3][0] && a->fb_alg == b->fb_alg;
}

int main(void) {
    v68_vblank_enable(0);

    for (u8 i = 0; i < 12; i++) {
        v68_fm_patch(0, &v68_patches[i]);
        v68_note(0, 4 * 12 + 9, 0, 8);
        v68_vsync();

        if (!(*V68_AUDIO_STATUS & 0x0001))
            fail("silent ", i);

        for (u8 f = 0; f < 37; f++)
            v68_vsync();

        for (u8 j = 0; j < i; j++)
            if (same(&v68_patches[i], &v68_patches[j]))
                fail("duplicate ", i);
    }

    v68_puts("ok\n");
    return 0;
}
