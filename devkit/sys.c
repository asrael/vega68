#include "mem.h" // IWYU pragma: keep
#include "sys.h"

extern u8 __bss_start[], __bss_end[], __data_start[], __data_end[], __data_load[];

int main(void);

static volatile bool frame_ready;
static void (*volatile hblank_hook)(u16 line);
static void (*volatile vblank_hook)(void);

void (*v68_sound_hook)(void);

void _start(void) {
    memcpy(__data_start, __data_load, (usize)(__data_end - __data_start));
    memset(__bss_start, 0, (usize)(__bss_end - __bss_start));

    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");
    v68_exit(main());
}

void v68_exit(i32 code) {
    *V68_EXIT = (u16)code;

    while (true)
        __asm__ volatile("stop #0x2700" ::: "cc");
}

void v68_hblank(void) {
    void (*hook)(u16) = hblank_hook;

    if (hook) hook(*V68_VDP_STATUS & V68_LINE_MASK);

    *V68_IRQ_ACK = V68_IRQ_LINE;
}

void v68_hblank_enable(u16 first, u16 every, void (*hook)(u16 line)) {
    hblank_hook        = hook;
    *V68_LINE_COMPARE  = first;
    *V68_LINE_INTERVAL = every;
    *V68_IRQ_ENABLE   |= V68_IRQ_LINE;
}

char *v68_itoa(i32 n, char *buf) {
    char digits[10];
    char *p = buf;
    u32 v = n < 0 ? -(u32)n : (u32)n;
    i32 len = 0;

    do {
        digits[len++] = (char)('0' + v % 10);
        v /= 10;
    } while (v);

    if (n < 0)
        *p++ = '-';

    while (len)
        *p++ = digits[--len];

    *p = 0;

    return buf;
}

void v68_vblank(void) {
    void (*hook)(void) = vblank_hook;

    if (hook) hook();

    frame_ready = true;
    *V68_IRQ_ACK = V68_IRQ_VBLANK;
}

void v68_vblank_enable(void (*hook)(void)) {
    vblank_hook      = hook;
    *V68_IRQ_ENABLE |= V68_IRQ_VBLANK;
}

void v68_vsync(void) {
    while (true) {
        __asm__ volatile("move.w #0x2700, %%sr" ::: "cc");

        if (frame_ready) break;

        __asm__ volatile("stop #0x2000" ::: "cc");
    }

    frame_ready = false;
    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");

    if (v68_sound_hook) v68_sound_hook();
}
