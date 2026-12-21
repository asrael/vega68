//*//////////////////////////////////////////////////////////////////////////////*
//                                                                               *
//                                                                               *
//  /\\\\\\\\\\\\\________/\\\\\_______/\\\\\_____/\\\_____/\\\\\\\\\\\\         *
//  \/\\\/////////\\\____/\\\///\\\____\/\\\\\\___\/\\\___/\\\//////////         *   
//   \/\\\_______\/\\\__/\\\/__\///\\\__\/\\\/\\\__\/\\\__/\\\____________       *    
//    \/\\\\\\\\\\\\\/__/\\\______\//\\\_\/\\\//\\\_\/\\\_\/\\\____/\\\\\\\      *    
//     \/\\\/////////___\/\\\_______\/\\\_\/\\\\//\\\\/\\\_\/\\\___\/////\\\     *    
//      \/\\\____________\//\\\______/\\\__\/\\\_\//\\\/\\\_\/\\\_______\/\\\    *   
//       \/\\\_____________\///\\\__/\\\____\/\\\__\//\\\\\\_\/\\\_______\/\\\   *  
//        \/\\\_______________\///\\\\\/_____\/\\\___\//\\\\\_\//\\\\\\\\\\\\/   * 
//         \///__________________\/////_______\///_____\/////___\////////////    *
//                                                                               *
//                                                                               *
//*//////////////////////////////////////////////////////////////////////////////*

#include "v68.h"

#define SCREEN_W       320
#define SCREEN_H       180

#define FRAC_BITS        8

#define BALL_SIZE        4
#define BALL_R        (BALL_SIZE / 2)
#define BALL_TILE     1000
#define BALL_SPEED    (2 << FRAC_BITS)
#define BALL_ACCEL      16
#define BALL_MAX      (4 << FRAC_BITS)
#define DEFLECT         40

#define SERVE_X       (SCREEN_W / 2)
#define SERVE_Y       (SCREEN_H / 2)
#define SERVE_VY      (3 << (FRAC_BITS - 1))
#define SERVE_FRAMES    45

#define PADDLE_W         4
#define PADDLE_H        28
#define PADDLE_TILE   1010
#define PLAYER_X         8
#define PLAYER_SPEED     3
#define AI_X          (SCREEN_W - PLAYER_X - PADDLE_W)
#define AI_SPEED         2

#define DASH_W           2
#define DASH_H           6
#define DASH_STEP       12

#define SCORE_SCALE      2
#define SCORE_DIGIT   (8 * SCORE_SCALE)
#define SCORE_GAP       16
#define SCORE_Y          8
#define PLAYER_SCORE_X (SCREEN_W / 2 - SCORE_GAP - 2 * SCORE_DIGIT)
#define AI_SCORE_X    (SCREEN_W / 2 + SCORE_GAP)
#define WIN_SCORE       11

#define SFX_CH           8
#define NOTE_MISS       36
#define NOTE_WALL       60
#define NOTE_PADDLE     72

#define BLACK   0
#define WHITE   1

static void ball_sfx(u8 note) {
    v68_note_on(SFX_CH, note, 12);
}

static i32 bounce(i32 vx) {
    i32 speed = v68_min(v68_abs(vx) + BALL_ACCEL, BALL_MAX);

    return vx < 0 ? speed : -speed;
}

static i32 deflect(i32 by, i32 paddle_y) {
    i32 ball_mid = by >> FRAC_BITS;
    i32 paddle_mid = paddle_y + PADDLE_H / 2;

    return (ball_mid - paddle_mid) * DEFLECT;
}

static bool hits_paddle(i32 px, i32 py, i32 paddle_x, i32 paddle_y) {
    return px + BALL_R >= paddle_x && px - BALL_R <= paddle_x + PADDLE_W &&
           py + BALL_R >= paddle_y && py - BALL_R <= paddle_y + PADDLE_H;
}

static void draw_message(i32 y, const char *s, i32 scale) {
    i32 w = 0;

    for (const char *p = s; *p; p++) w += 8 * scale;

    i32 x = (SCREEN_W - w) / 2;

    v68_fill(x - 4, y - 4, w + 8, 8 * scale + 8, BLACK);
    v68_text(x, y, s, scale, WHITE);
}

static void draw_paddle(i32 slot, i32 x, i32 y) {
    v68_sprite(slot, (V68_SpriteDesc) {
        .x = x,
        .y = y,
        .tile = PADDLE_TILE,
        .w = PADDLE_W,
        .h = PADDLE_H
    });
}

static void draw_score(i32 x, i32 score, bool align_right) {
    char buf[12];

    v68_fill(x, SCORE_Y, 2 * SCORE_DIGIT, SCORE_DIGIT, BLACK);

    if (align_right && score < 10) x += SCORE_DIGIT;

    v68_text(x, SCORE_Y, v68_itoa(score, buf), SCORE_SCALE, WHITE);
}

static void draw_court(void) {
    v68_fill(0, 0, SCREEN_W, SCREEN_H, BLACK);

    for (i32 y = 0; y < SCREEN_H; y += DASH_STEP) {
        if (y == SERVE_Y / DASH_STEP * DASH_STEP) continue;
        v68_fill(SCREEN_W / 2 - DASH_W / 2, y + (DASH_STEP - DASH_H) / 2, DASH_W, DASH_H, WHITE);
    }

    draw_score(PLAYER_SCORE_X, 0, true);
    draw_score(AI_SCORE_X, 0, false);
}

int main(void) {
    i32 player_y = (SCREEN_H - PADDLE_H) / 2;
    i32 ai_y = player_y;
    i32 player_score = 0, ai_score = 0;
    i32 bx = SERVE_X << FRAC_BITS, by = SERVE_Y << FRAC_BITS;
    i32 vx = BALL_SPEED, vy = SERVE_VY;
    i32 serve_wait = SERVE_FRAMES;
    bool game_over = false;

    V68_PALETTE[BLACK] = 0x202020;
    V68_PALETTE[WHITE] = 0xFEFEFE;

    v68_canvas(0, 1);
    v68_tile_fill(BALL_TILE, BALL_SIZE, BALL_SIZE, WHITE);
    v68_tile_fill(PADDLE_TILE, PADDLE_W, PADDLE_H, WHITE);
    draw_court();

    v68_psg_envelope(SFX_CH, (V68_Envelope){ .decay = 8 });
    v68_vblank_enable(0);

    while (true) {
        v68_vsync(); // wait for the frame

        u16 pad = *V68_PAD_1;

        if (game_over) {
            if (pad & V68_PAD_START) {
                player_score = ai_score = 0;
                game_over = false;
                draw_court();
            }

            continue;
        }

        if (pad & V68_PAD_UP) player_y -= PLAYER_SPEED;
        if (pad & V68_PAD_DOWN) player_y += PLAYER_SPEED;

        player_y = v68_clamp(player_y, 0, SCREEN_H - PADDLE_H);

        i32 target = (by >> FRAC_BITS) - PADDLE_H / 2;

        if (vx > 0) {
            if (ai_y < target - AI_SPEED) ai_y += AI_SPEED;
            else if (ai_y > target + AI_SPEED) ai_y -= AI_SPEED;
        }

        ai_y = v68_clamp(ai_y, 0, SCREEN_H - PADDLE_H);

        if (serve_wait > 0) {
            serve_wait--;
        } else {
            bx += vx;
            by += vy;
        }

        if (by < BALL_R << FRAC_BITS || by > (SCREEN_H - BALL_R) << FRAC_BITS) {
            vy = -vy;
            by += vy;
            ball_sfx(NOTE_WALL);
        }

        i32 px = bx >> FRAC_BITS;
        i32 py = by >> FRAC_BITS;

        if (vx < 0 && hits_paddle(px, py, PLAYER_X, player_y)) {
            vx = bounce(vx);
            vy = deflect(by, player_y);
            ball_sfx(NOTE_PADDLE);
        }

        if (vx > 0 && hits_paddle(px, py, AI_X, ai_y)) {
            vx = bounce(vx);
            vy = deflect(by, ai_y);
            ball_sfx(NOTE_PADDLE);
        }

        if (bx < -(BALL_R << FRAC_BITS) || bx > (SCREEN_W + BALL_R) << FRAC_BITS) {
            if (bx < 0) draw_score(AI_SCORE_X, ++ai_score, false);
            else draw_score(PLAYER_SCORE_X, ++player_score, true);

            v68_note(SFX_CH, NOTE_MISS, 12, 20);
            vx = bx < 0 ? BALL_SPEED : -BALL_SPEED;
            vy = SERVE_VY;
            bx = SERVE_X << FRAC_BITS;
            by = SERVE_Y << FRAC_BITS;
            serve_wait = SERVE_FRAMES;

            if (player_score == WIN_SCORE || ai_score == WIN_SCORE) {
                draw_message(56, player_score == WIN_SCORE ? "YOU WIN" : "YOU LOSE", 2);
                draw_message(112, "PRESS START", 1);
                game_over = true;
            }
        }

        // draw paddle sprites
        draw_paddle(0, PLAYER_X, player_y);
        draw_paddle(1, AI_X, ai_y);

        // draw ball sprite
        v68_sprite(2, (V68_SpriteDesc) {
            .x = (bx >> FRAC_BITS) - BALL_R,
            .y = (by >> FRAC_BITS) - BALL_R,
            .tile = BALL_TILE,
            .w = BALL_SIZE,
            .h = BALL_SIZE
        });
    }
}
