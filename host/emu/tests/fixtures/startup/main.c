#include "v68.h"

static volatile u32 word = 0x12345678;
static volatile u8 odd[3] = { 1, 2, 3 };
static volatile u32 blank;
static volatile u8 tail[5];

static bool fresh(void) {
    return word == 0x12345678 && odd[0] == 1 && odd[1] == 2 && odd[2] == 3 && blank == 0 &&
           tail[0] == 0 && tail[4] == 0;
}

void main(void) {
    u8 boots = V68_VRAM[0];

    v68_puts(fresh() ? "fresh\n" : "stale\n");

    word = 0;
    odd[2] = 0;
    blank = 0xFFFFFFFF;
    tail[4] = 0xFF;

    if (boots == 0) {
        V68_VRAM[0] = 1;
        v68_reset();
    }

    *V68_DEBUG_PUTC = 0x04;
}
