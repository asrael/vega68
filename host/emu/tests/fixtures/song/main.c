#include "v68.h"

#define SQUARE 0x0100
#define ATTEN  (V68_AUDIO_CH(8)[2])
#define TL     (V68_AUDIO_CH(0)[1])
#define FULL   0x0F

static const char *square[] = { "c4 d4 c4 d4" };
static const char *drone[] = { "c4 - - -" };
static const V68_Track tracks[] = {
    { .bars = square, .bar_count = 1, .ch = 8 },
    { .bars = drone, .bar_count = 1, .ch = 0, .patch = V68_PATCH_ORGAN },
};
static const V68_Section sections[] = { { .tracks = tracks, .track_count = 2, .bar_frames = 32 } };
static const V68_Song song = { .sections = sections, .section_count = 1 };

static void wait(i32 frames) {
    while (frames--)
        v68_vsync();
}

static i32 notes(i32 frames) {
    u8 last = V68_AUDIO_CH(8)[1];
    i32 n = 0;

    while (frames--) {
        v68_vsync();
        n += V68_AUDIO_CH(8)[1] != last;
        last = V68_AUDIO_CH(8)[1];
    }

    return n;
}

int main(void) {
    v68_vblank_enable(0);

    if (v68_song_start(&song) != 0)
        return 1;

    wait(2);

    bool full = ATTEN == 6 && TL == FULL;

    v68_song_volume(10);

    bool lower = ATTEN == 11 && TL == FULL + 15;

    v68_song_volume(0);

    bool mute = ATTEN == 15 && TL == 127;

    v68_song_volume(15);
    wait(9);

    if (full && lower && mute && ATTEN == 6 && TL == FULL)
        v68_puts("volume ok\n");

    i32 normal = notes(64);

    v68_song_tempo(200);

    i32 fast = notes(64);

    v68_song_tempo(50);

    i32 slow = notes(64);

    v68_song_tempo(100);

    if (normal == 8 && fast == 16 && slow == 4)
        v68_puts("tempo ok\n");

    v68_song_pause();

    bool quiet = !(*V68_AUDIO_STATUS & SQUARE) && notes(20) == 0 && !(*V68_AUDIO_STATUS & SQUARE);

    v68_song_resume();
    wait(9);

    if (quiet && (*V68_AUDIO_STATUS & SQUARE))
        v68_puts("pause ok\n");

    v68_song_fade(0, 30);
    wait(15);

    bool half = TL > FULL && TL < 127;

    wait(16);

    bool gone = TL == 127 && !(*V68_AUDIO_STATUS & SQUARE);

    if (v68_song_start(&song) != 0)
        return 1;

    wait(2);

    if (half && gone && TL == FULL && ATTEN == 6)
        v68_puts("fade ok\n");

    return 0;
}
