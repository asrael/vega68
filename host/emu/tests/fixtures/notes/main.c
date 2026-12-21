#include "v68.h"

#define SQUARE 0x0200
#define TIMED  0x0400
#define NOISE  0x0800

int main(void) {
    v68_vblank_enable(0);
    v68_note_on(9, 4 * 12, 15);
    v68_note_on(11, V68_NOISE_SNARE, 13);

    if (V68_AUDIO_CH(9)[0] == 428 >> 8 && V68_AUDIO_CH(9)[1] == (428 & 0xFF) &&
        V68_AUDIO_CH(9)[2] == 6 && V68_AUDIO_CH(11)[0] == 5 && V68_AUDIO_CH(11)[2] == 5 &&
        (*V68_AUDIO_STATUS & (SQUARE | NOISE)) == (SQUARE | NOISE))
        v68_puts("on ok\n");

    v68_note_off(9);
    v68_note_off(11);

    if (!(*V68_AUDIO_STATUS & (SQUARE | NOISE)))
        v68_puts("off ok\n");

    v68_note(10, 4 * 12, 15, 259);

    for (u16 f = 0; f < 258; f++)
        v68_vsync();

    bool held = *V68_AUDIO_STATUS & TIMED;

    v68_vsync();

    if (held && !(*V68_AUDIO_STATUS & TIMED))
        v68_puts("timed ok\n");

    v68_psg_envelope(9, (V68_Envelope){ .decay = 4 });
    v68_note_on(9, 4 * 12, 15);

    bool peak = V68_AUDIO_CH(9)[2] == 6;

    v68_vsync();
    v68_vsync();

    bool falling = V68_AUDIO_CH(9)[2] > 6 && V68_AUDIO_CH(9)[2] < 15;

    v68_vsync();
    v68_vsync();

    if (peak && falling && V68_AUDIO_CH(9)[2] == 15)
        v68_puts("decay ok\n");

    v68_psg_envelope(8, (V68_Envelope){ .attack = 2, .sustain = 15, .release = 4 });
    v68_note_on(8, 4 * 12, 15);

    bool rising = V68_AUDIO_CH(8)[2] == 15;

    for (u8 f = 0; f < 6; f++)
        v68_vsync();

    bool held_full = V68_AUDIO_CH(8)[2] == 6;

    v68_note_off(8);
    v68_vsync();

    bool tail = V68_AUDIO_CH(8)[2] > 6 && V68_AUDIO_CH(8)[2] < 15;

    for (u8 f = 0; f < 3; f++)
        v68_vsync();

    if (rising && held_full && tail && V68_AUDIO_CH(8)[2] == 15)
        v68_puts("release ok\n");

    return 0;
}
