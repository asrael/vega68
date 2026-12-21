//*///////////////////////////////////////////////*
//                                                *
//                 /\\\\\                         *
//                /\\\///                         *
//                /\\\                            *
//  /\\\\\\\\___/\\\\\\\\\____/\\\____/\\\        *
//  /\\\////\\\_\////\\\//____\///\\\/\\\/        *
//  \//\\\\\\\\\____\/\\\________\///\\\/         *
//    \///////\\\____\/\\\_________/\\\/\\\       *
//     /\\_____\\\____\/\\\_______/\\\/\///\\\    *
//     \//\\\\\\\\_____\///_______\///____\///    *
//       \////////                                *
//                                                *
//*///////////////////////////////////////////////*

#ifndef V68_GFX_H
#define V68_GFX_H

#include "types.h"

#define V68_VRAM_SIZE         0x80000
#define V68_TILE_COUNT        4096
#define V68_TILEMAP_COLS      128
#define V68_TILEMAP_ROWS      128
#define V68_TILEMAP_CELLS     (V68_TILEMAP_COLS * V68_TILEMAP_ROWS)
#define V68_TILEMAP_PLANES    4
#define V68_SPRITE_COUNT      128
#define V68_PALETTE_SIZE      256
#define V68_BRIGHTNESS_LEVELS 256
#define V68_CANVAS_COLS       40
#define V68_CANVAS_ROWS       23
#define V68_CANVAS_TILES      (V68_CANVAS_COLS * V68_CANVAS_ROWS)
#define V68_FONT_GLYPHS       95

#define V68_VRAM            ((volatile u8 *)0x03000000)
#define V68_TILES           ((volatile V68_Tile *)0x03000000)
#define V68_TILEMAPS        ((volatile V68_Tilemap *)0x03040000)
#define V68_SPRITES         ((volatile V68_Sprite *)0x03060000)
#define V68_SCROLL          ((volatile V68_Scroll *)0x03061000)
#define V68_SCROLL_HI_LINES ((volatile u16 (*)[360])0x03062000)
#define V68_PALETTE         ((volatile u32 *)0x03080000)
#define V68_TILES_HI        ((volatile V68_TileHi *)0x03100000)
#define V68_BRIGHTNESS      ((volatile u16 *)0xFF000010)
#define V68_SCREEN_MODE     ((volatile u16 *)0xFF000018)

#define V68_MODE_LO 0
#define V68_MODE_HI 1

#define V68_HFLIP 0x1000
#define V68_VFLIP 0x2000
#define V68_HI    0x4000

typedef struct {
    struct { u16 h, v; } plane[4];
    u16 line_h[4][180];
    u16 col_v[4][40];
} V68_Scroll;

typedef struct {
	i16 x, y;
	u16 ctrl, attr;
} V68_Sprite;

typedef struct {
    i16 x, y;
    u16 tile;
    u16 flags;
    u16 w, h;
    u16 pal;
    bool off;
} V68_SpriteDesc;

typedef struct {
	u8 px[8][8];
} V68_Tile;

typedef struct {
	u8 px[16][16];
} V68_TileHi;

typedef struct {
	u16 cell[V68_TILEMAP_ROWS][V68_TILEMAP_COLS];
} V68_Tilemap;

extern const u8 v68_font[V68_FONT_GLYPHS][8];

void v68_canvas(i32 plane, i32 tile_base);
void v68_fill(i32 x, i32 y, i32 w, i32 h, u8 color);
void v68_mode(u8 mode);
volatile u8 *v68_pixel(i32 x, i32 y);
i32 v68_screen_h(void);
i32 v68_screen_w(void);
void v68_scroll(i32 plane, u16 h, u16 v);
void v68_sprite(i32 i, V68_SpriteDesc desc);
void v68_text(i32 x, i32 y, const char *s, i32 scale, u8 color);
void v68_tile_fill(i32 tile, i32 w, i32 h, u8 color);
i32 v68_tile_px(void);

#endif
