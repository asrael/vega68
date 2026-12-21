#include "v68.h"

static void draw(void) {
    i32 side = (40 + v68_tile_px() - 1) / v68_tile_px() * v68_tile_px();

    v68_canvas(0, 1);
    *v68_pixel(0, 0) = 1;
    *v68_pixel(v68_screen_w() - 1, v68_screen_h() - 1) = 2;

    for (i32 i = 0; i < 32; i++) {
        *v68_pixel(4 + i, 4 + i) = 3;
    }

    v68_fill(200, 100, 30, 20, 4);
    v68_tile_fill(1000, side, side, 5);
    v68_tile_fill(1100, v68_tile_px(), v68_tile_px(), 2);
    v68_tile_fill(1200, 12, 10, 4);
    v68_sprite(0, (V68_SpriteDesc){ .x = 300, .y = 200, .tile = 1000, .w = 40, .h = 40 });
    v68_sprite(2, (V68_SpriteDesc){ .x = 50, .y = 150, .tile = 1200, .w = 12, .h = 10 });
}

int main(void) {
    u8 mode = V68_MODE_HI;
    u16 held = 0;
    bool follow = false;

    v68_vblank_enable(0);
    v68_mode(mode);

    if (v68_screen_w() != 640 || v68_screen_h() != 360 || v68_tile_px() != 16 ||
        *V68_SCREEN_MODE != V68_MODE_LO) {
        v68_puts("bad\n");
    }

    V68_PALETTE[1] = 0xFF0000;
    V68_PALETTE[2] = 0x00FF00;
    V68_PALETTE[3] = 0x0000FF;
    V68_PALETTE[4] = 0xFFFF00;
    V68_PALETTE[5] = 0xFFFFFF;
    draw();

    if (*v68_pixel(0, 0) != 1 || *v68_pixel(639, 359) != 2 || *v68_pixel(20, 20) != 3 ||
        *v68_pixel(1, 0) != 0 || *v68_pixel(200, 100) != 4 || *v68_pixel(229, 119) != 4) {
        v68_puts("bad\n");
    } else {
        v68_puts("ok\n");
    }

    while (true) {
        u16 pad = *V68_PAD_1;

        v68_vsync();

        if (pad & ~held & V68_PAD_A) {
            mode = !mode;
            v68_mode(mode);
            draw();
            follow = true;
        }

        if (pad & ~held & V68_PAD_B) {
            v68_scroll(0, 4, 2);
            v68_sprite(1, (V68_SpriteDesc){ .off = true });
            follow = false;
        }

        held = pad;

        if (follow) {
            v68_sprite(1, (V68_SpriteDesc){ .x = *V68_MOUSE_X, .y = *V68_MOUSE_Y, .tile = 1100 });
        }
    }
}
