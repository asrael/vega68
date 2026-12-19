#include "afx.h"

static void putdec(u32 v) {
    if (v >= 10)
        *V68_DEBUG_PUTC = (char)('0' + v / 10);
    *V68_DEBUG_PUTC = (char)('0' + v % 10);
}

static void puthex(u8 v) {
    static const char digits[] = "0123456789abcdef";

    *V68_DEBUG_PUTC = digits[v >> 4];
    *V68_DEBUG_PUTC = digits[v & 0x0F];
}

int main(void) {
    v68_vblank_enable(0);

    for (u8 i = 0; i < 12; i++) {
        const V68_Patch *p = &v68_patches[i];

        v68_fm_patch(0, p);
        v68_note_on(0, 4 * 12 + 9, 0);

        bool on = false;
        for (u8 f = 0; f < 8; f++) {
            v68_vsync();
            if (*V68_AUDIO_STATUS & 0x0001)
                on = true;
        }

        v68_puts("p");
        putdec(i);
        *V68_DEBUG_PUTC = ' ';
        puthex(p->op[0][0]);
        *V68_DEBUG_PUTC = ' ';
        puthex(p->op[1][0]);
        *V68_DEBUG_PUTC = ' ';
        puthex(p->op[2][0]);
        *V68_DEBUG_PUTC = ' ';
        puthex(p->op[3][0]);
        *V68_DEBUG_PUTC = ' ';
        puthex(p->fb_alg);
        if (on)
            v68_puts(" on");
        v68_puts("\n");

        v68_note_off(0);
        for (u8 f = 0; f < 30; f++)
            v68_vsync();
    }

    v68_note_on(9, 4 * 12, 15);
    v68_note_on(11, V68_NOISE_SNARE, 13);

    if (V68_AUDIO_CH(9)[0] != 428 >> 8 || V68_AUDIO_CH(9)[1] != (428 & 0xFF) ||
        V68_AUDIO_CH(9)[2] != 6 || V68_AUDIO_CH(11)[0] != 5 || V68_AUDIO_CH(11)[2] != 5 ||
        (*V68_AUDIO_STATUS & 0x0A00) != 0x0A00)
        v68_puts("bad note on\n");

    v68_note_off(9);
    v68_note_off(11);

    if (*V68_AUDIO_STATUS & 0x0A00)
        v68_puts("bad note off\n");

    v68_puts("ok\n");
    return 0;
}
