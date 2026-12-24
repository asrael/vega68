#include "v68.h"

#define P(x) put(#x, (u32)(x))

extern u8 __data_start[];

static void put(const char *name, u32 v) {
    v68_puts(name);
    *V68_DEBUG_PUTC = ' ';

    for (i32 i = 28; i >= 0; i -= 4)
        *V68_DEBUG_PUTC = "0123456789abcdef"[(v >> i) & 0xF];

    *V68_DEBUG_PUTC = '\n';
}

int main(void) {
    P(V68_VRAM);
    P(V68_TILES);
    P(V68_TILEMAPS);
    P(V68_SPRITES);
    P(V68_SCROLL);
    P(V68_SCROLL_HI_LINES);
    P(V68_PALETTE);
    P(V68_TILES_HI);
    P(__data_start);

    P(V68_VDP_STATUS);
    P(V68_IRQ_ENABLE);
    P(V68_IRQ_ACK);
    P(V68_LINE_COMPARE);
    P(V68_BRIGHTNESS);
    P(V68_LINE_INTERVAL);
    P(V68_SCREEN_MODE);
    P(V68_PAD_1);
    P(V68_PAD_2);
    P(V68_MOUSE_X);
    P(V68_MOUSE_Y);
    P(V68_MOUSE_BTN);
    P(V68_KEY);
    P(V68_KEY_MODS);
    P(V68_DEBUG_PUTC);
    P(V68_EXIT);
    P(V68_FILE_NAME);
    P(V68_FILE_BUF);
    P(V68_FILE_LEN);
    P(V68_FILE_CMD);
    P(V68_FILE_RESULT);
    P(V68_FILE_LOAD);
    P(V68_FILE_SAVE);
    P(V68_FILE_LIST);
    P(V68_FILE_DELETE);
    P(V68_FILE_NO_DISK);
    P(V68_FILE_BAD_NAME);
    P(V68_FILE_NOT_FOUND);
    P(V68_FILE_BAD_BUFFER);
    P(V68_FILE_FAILED);
    P(V68_FILE_NAME_MAX);
    P(V68_AUDIO_CH(0));
    P(V68_AUDIO_KEYON);

    P(V68_VBLANK);
    P(V68_LINE_MASK);
    P(V68_VRAM_SIZE);
    P(V68_PALETTE_SIZE);
    P(V68_BRIGHTNESS_LEVELS);
    P(V68_TILEMAP_COLS);
    P(V68_TILEMAP_ROWS);
    P(V68_TILEMAP_CELLS);
    P(V68_TILEMAP_PLANES);
    P(V68_SPRITE_COUNT);
    P(sizeof(V68_Sprite));
    P(sizeof(V68_Tilemap));

    P(V68_HFLIP);
    P(V68_VFLIP);
    P(V68_HI);

    P(V68_PAD_UP);
    P(V68_PAD_DOWN);
    P(V68_PAD_LEFT);
    P(V68_PAD_RIGHT);
    P(V68_PAD_A);
    P(V68_PAD_B);
    P(V68_PAD_X);
    P(V68_PAD_Y);
    P(V68_PAD_START);
    P(V68_PAD_SELECT);
    P(V68_PAD_L);
    P(V68_PAD_R);
    P(V68_MOUSE_L);
    P(V68_MOUSE_R);
    P(V68_KEY_LEFT);
    P(V68_KEY_RIGHT);
    P(V68_KEY_UP);
    P(V68_KEY_DOWN);
    P(V68_KEY_SHIFT);
    P(V68_KEY_CTRL);
    P(V68_KEY_ALT);

    return 0;
}
