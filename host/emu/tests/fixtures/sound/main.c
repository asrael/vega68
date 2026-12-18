#include "afx.h"

static const V68_Patch ping = {
    .op = { { 0x01, 0, 0x1F, 0, 0, 0x05, 0 },
            { 0x01, 127, 0x1F, 0, 0, 0, 0 },
            { 0x01, 127, 0x1F, 0, 0, 0, 0 },
            { 0x01, 127, 0x1F, 0, 0, 0, 0 } },
    .fb_alg = 0x07,
    .echo = 1,
};

static const char *lead[] = { "a4 [c#5 eb5]@2 ~ g4@1", "- ~ - e4" };
static const char *bass[] = { "a2 ~ a2 ~", "e2 - ~ a2" };
static const char *square[] = { "a2 cb3 ~ a4", "b#2 d3 f3 a2" };
static const char *perc[] = { "k - s h", "k ~ s h" };
static const char *drone[] = { "c4 - - -" };
static const char *hush[] = { "a3 a3 a3 a3" };
static const char *tick[] = { "h h h h" };
static const V68_Track verse[] = {
    { .bars = lead, .bar_count = 2, .ch = 0, .patch_ptr = &ping },
    { .bars = bass, .bar_count = 2, .ch = 1, .level = 13, .patch_ptr = &ping },
    { .bars = square, .bar_count = 2, .ch = 8, .level = 13 },
    { .bars = perc, .bar_count = 2, .ch = 11, .level = 14 },
};
static const V68_Track bridge[] = {
    { .bars = drone, .bar_count = 1, .ch = 0, .patch = V68_PATCH_ORGAN, .level = 20 },
    { .bars = hush, .bar_count = 1, .ch = 9, .level = 4 },
    { .bars = tick, .bar_count = 1, .ch = 11, .level = 1 },
};
static const V68_Section sections[] = {
    { .tracks = verse, .track_count = 4, .bar_frames = 24 },
    { .tracks = bridge, .track_count = 3, .bar_frames = 24 },
};
static const V68_Song song = { .sections = sections, .section_count = 2, .loop_section = 0 };

void main(void) {
    v68_vblank_enable(0);

    if (v68_song_start(&song) != 0) {
        *V68_DEBUG_PUTC = 0x04;
        while (true) {}
    }

    for (i32 i = 0; i < 78; i++)
        v68_wait_vblank();

    v68_puts("ok\n");
    *V68_DEBUG_PUTC = 0x04;
    while (true) {}
}
