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

#define SCREEN_W       640
#define SCREEN_H       360

#define FRAC_BITS        8

#define BALL_SIZE        8
#define BALL_R        (BALL_SIZE / 2)
#define BALL_TILE     1000
#define BALL_SPEED    (4 << FRAC_BITS)
#define BALL_ACCEL      32
#define BALL_MAX      (8 << FRAC_BITS)
#define DEFLECT         40

#define SERVE_X       (SCREEN_W / 2)
#define SERVE_Y       (SCREEN_H / 2)
#define SERVE_VY      (3 << FRAC_BITS)
#define SERVE_FRAMES    45

#define TRAIL_FRAMES     4
#define TRAIL_MAX      (TRAIL_FRAMES * 2)
#define TRAIL_START   (6 << FRAC_BITS)
#define TRAIL_STEP      96

#define PADDLE_W         8
#define PADDLE_H        56
#define PADDLE_TILE   1016
#define PLAYER_X        16
#define PLAYER_SPEED     6
#define AI_X          (SCREEN_W - PLAYER_X - PADDLE_W)
#define AI_SPEED         4

#define DASH_W           4
#define DASH_H          12
#define DASH_STEP       24

#define SCORE_SCALE      4
#define SCORE_DIGIT   (8 * SCORE_SCALE)
#define SCORE_GAP       32
#define SCORE_Y         16
#define PLAYER_SCORE_X (SCREEN_W / 2 - SCORE_GAP - 2 * SCORE_DIGIT)
#define AI_SCORE_X    (SCREEN_W / 2 + SCORE_GAP)
#define WIN_SCORE       11

#define PROMPT_SCALE     2
#define MESSAGE_SCALE    4
#define MESSAGE_Y      112
#define PROMPT_Y       224
#define MATCH_FRAMES    90

#define SFX_CH           8
#define NOTE_MISS       36
#define NOTE_WALL       60
#define NOTE_PADDLE     72

#define BLACK   0
#define WHITE   1

#define BLACK_LEVEL 0x20
#define TRAIL_LEVEL 0xB0
#define WHITE_LEVEL 0xFE
#define GREY(level) ((u32)(level) * 0x010101)

typedef struct {
    i32 player_y, ai_y;
    i32 player_score, ai_score;
    i32 bx, by, vx, vy;
    i32 serve_wait;
    bool game_over, match_point, paused, quit;
    i32 path_x[TRAIL_FRAMES + 1], path_y[TRAIL_FRAMES + 1];
} Pong;

static void draw_ball(const i32 *path_x, const i32 *path_y, i32 trail);
static void draw_paddle(i32 slot, i32 x, i32 y);
static void draw_scores(i32 player_score, i32 ai_score);
static void serve(Pong *g, i32 vx);
static i32 trail_length(i32 vx, i32 vy);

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

static void draw(const Pong *g) {
    draw_paddle(0, PLAYER_X, g->player_y);
    draw_paddle(1, AI_X, g->ai_y);
    draw_ball(g->path_x, g->path_y, g->serve_wait > 0 ? 0 : trail_length(g->vx, g->vy));
}

static void draw_ball(const i32 *path_x, const i32 *path_y, i32 trail) {
    for (i32 i = 0; i <= TRAIL_MAX; i++) {
        i32 newer = i / 2, older = (i + 1) / 2;
        i32 x = (path_x[newer] + path_x[older]) / 2;
        i32 y = (path_y[newer] + path_y[older]) / 2;

        v68_sprite(2 + i, (V68_SpriteDesc) {
            .x = (x >> FRAC_BITS) - BALL_R,
            .y = (y >> FRAC_BITS) - BALL_R,
            .tile = BALL_TILE + i,
            .w = BALL_SIZE,
            .h = BALL_SIZE,
            .off = i > trail
        });
    }
}

static void draw_court(i32 player_score, i32 ai_score) {
    v68_fill(0, 0, SCREEN_W, SCREEN_H, BLACK);

    for (i32 y = 0; y < SCREEN_H; y += DASH_STEP) {
        if (y == SERVE_Y / DASH_STEP * DASH_STEP) continue;
        v68_fill(SCREEN_W / 2 - DASH_W / 2, y + (DASH_STEP - DASH_H) / 2, DASH_W, DASH_H, WHITE);
    }

    draw_scores(player_score, ai_score);
}

static void draw_message(i32 y, const char *s, i32 scale) {
    i32 w = 0;

    for (const char *p = s; *p; p++) w += 8 * scale;

    i32 x = (SCREEN_W - w) / 2;

    v68_fill(x - 8, y - 8, w + 16, 8 * scale + 16, BLACK);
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

static void draw_scores(i32 player_score, i32 ai_score) {
    draw_score(PLAYER_SCORE_X, player_score, true);
    draw_score(AI_SCORE_X, ai_score, false);
}

static bool hits_paddle(i32 px, i32 py, i32 paddle_x, i32 paddle_y) {
    return px + BALL_R >= paddle_x && px - BALL_R <= paddle_x + PADDLE_W &&
           py + BALL_R >= paddle_y && py - BALL_R <= paddle_y + PADDLE_H;
}

static bool in_ball(i32 x, i32 y) {
    i32 dx = x * 2 + 1 - BALL_SIZE;
    i32 dy = y * 2 + 1 - BALL_SIZE;

    return dx * dx + dy * dy <= BALL_SIZE * BALL_SIZE;
}

static void make_ball_tiles(void) {
    for (i32 i = 0; i <= TRAIL_MAX; i++) {
        for (i32 y = 0; y < BALL_SIZE; y++)
            for (i32 x = 0; x < BALL_SIZE; x++)
                V68_TILES_HI[BALL_TILE + i].px[y][x] = in_ball(x, y) ? (u8)(WHITE + i) : BLACK;

        if (i > 0)
            V68_PALETTE[WHITE + i] =
                GREY(BLACK_LEVEL + (TRAIL_LEVEL - BLACK_LEVEL) * (TRAIL_MAX + 1 - i) / TRAIL_MAX);
    }
}

static void move_ball(Pong *g) {
    if (g->serve_wait > 0) {
        g->serve_wait--;

        if (g->serve_wait == 0 && g->match_point) {
            g->match_point = false;
            draw_court(g->player_score, g->ai_score);
        }

        return;
    }

    g->bx += g->vx;
    g->by += g->vy;

    if (g->by < BALL_R << FRAC_BITS || g->by > (SCREEN_H - BALL_R) << FRAC_BITS) {
        g->vy = -g->vy;
        g->by += g->vy;
        ball_sfx(NOTE_WALL);
    }

    i32 paddle_x = g->vx < 0 ? PLAYER_X : AI_X;
    i32 paddle_y = g->vx < 0 ? g->player_y : g->ai_y;

    if (hits_paddle(g->bx >> FRAC_BITS, g->by >> FRAC_BITS, paddle_x, paddle_y)) {
        g->vx = bounce(g->vx);
        g->vy = deflect(g->by, paddle_y);
        ball_sfx(NOTE_PADDLE);
    }
}

static void move_paddles(Pong *g, u16 pad) {
    i32 target = (g->by >> FRAC_BITS) - PADDLE_H / 2;

    if (pad & V68_PAD_UP) g->player_y -= PLAYER_SPEED;
    if (pad & V68_PAD_DOWN) g->player_y += PLAYER_SPEED;

    if (g->vx > 0) {
        if (g->ai_y < target - AI_SPEED) g->ai_y += AI_SPEED;
        else if (g->ai_y > target + AI_SPEED) g->ai_y -= AI_SPEED;
    }

    g->player_y = v68_clamp(g->player_y, 0, SCREEN_H - PADDLE_H);
    g->ai_y = v68_clamp(g->ai_y, 0, SCREEN_H - PADDLE_H);
}

static void score_point(Pong *g) {
    bool ai_scored = g->bx < 0;
    i32 points = ai_scored ? ++g->ai_score : ++g->player_score;

    draw_scores(g->player_score, g->ai_score);
    v68_note(SFX_CH, NOTE_MISS, 12, 20);
    serve(g, ai_scored ? BALL_SPEED : -BALL_SPEED);

    if (points == WIN_SCORE) {
        draw_message(MESSAGE_Y, ai_scored ? "YOU LOSE" : "YOU WIN", MESSAGE_SCALE);
        draw_message(PROMPT_Y, "START: PLAY AGAIN  SELECT: QUIT", PROMPT_SCALE);
        g->game_over = true;
    } else if (points == WIN_SCORE - 1) {
        draw_message(MESSAGE_Y, "MATCH POINT", MESSAGE_SCALE);
        g->match_point = true;
        g->serve_wait = MATCH_FRAMES;
    }
}

static void serve(Pong *g, i32 vx) {
    g->bx = SERVE_X << FRAC_BITS;
    g->by = SERVE_Y << FRAC_BITS;
    g->vx = vx;
    g->vy = SERVE_VY;
    g->serve_wait = SERVE_FRAMES;
}

static i32 trail_length(i32 vx, i32 vy) {
    i32 ax = v68_abs(vx), ay = v68_abs(vy);
    i32 speed = v68_max(ax, ay) + v68_min(ax, ay) / 2;

    if (speed < TRAIL_START) return 0;

    return v68_min((speed - TRAIL_START) / TRAIL_STEP + 1, TRAIL_MAX);
}

static void update(Pong *g, u16 pad, u16 pressed) {
    if ((g->game_over || g->paused) && pressed & V68_PAD_SELECT) g->quit = true;

    if (g->game_over) {
        if (pressed & V68_PAD_START) {
            g->player_score = g->ai_score = 0;
            g->game_over = false;
            draw_court(g->player_score, g->ai_score);
        }

        return;
    }

    if (pressed & V68_PAD_START) {
        g->paused = !g->paused;
        draw_court(g->player_score, g->ai_score);

        if (g->paused) {
            draw_message(MESSAGE_Y, "PAUSED", MESSAGE_SCALE);
            draw_message(PROMPT_Y, "START: RESUME  SELECT: QUIT", PROMPT_SCALE);
        } else if (g->match_point) {
            draw_message(MESSAGE_Y, "MATCH POINT", MESSAGE_SCALE);
        }
    }

    if (g->paused) return;

    move_paddles(g, pad);
    move_ball(g);

    if (g->bx < -(BALL_R << FRAC_BITS) || g->bx > (SCREEN_W + BALL_R) << FRAC_BITS)
        score_point(g);

    for (i32 i = TRAIL_FRAMES; i > 0; i--) {
        g->path_x[i] = g->path_x[i - 1];
        g->path_y[i] = g->path_y[i - 1];
    }

    g->path_x[0] = g->bx;
    g->path_y[0] = g->by;
}

int main(void) {
    Pong g = { .player_y = (SCREEN_H - PADDLE_H) / 2, .ai_y = (SCREEN_H - PADDLE_H) / 2 };
    u16 held = 0;

    V68_PALETTE[BLACK] = GREY(BLACK_LEVEL);
    V68_PALETTE[WHITE] = GREY(WHITE_LEVEL);

    v68_mode(V68_MODE_HI);
    v68_canvas(0, 1);
    make_ball_tiles();
    v68_tile_fill(PADDLE_TILE, PADDLE_W, PADDLE_H, WHITE);

    draw_court(g.player_score, g.ai_score);
    serve(&g, BALL_SPEED);

    v68_psg_envelope(SFX_CH, (V68_Envelope){ .decay = 8 });
    v68_vblank_enable(0);

    while (!g.quit) {
        v68_vsync(); // wait for the frame

        u16 pad = *V68_PAD_1;

        update(&g, pad, pad & ~held);
        draw(&g);
        held = pad;
    }

    return 0;
}
