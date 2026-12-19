#include "gfx.h"
#include "mem.h" // IWYU pragma: keep
#include "sys.h"

extern u8 __bss_end[], __bss_start[], __data_end[], __data_load[], __data_start[];

void main(void);

static volatile bool frame_ready;
static void (*volatile hblank_hook)(u16 line);
static void (*volatile vblank_hook)(void);

void _start(void) {
    memcpy(__data_start, __data_load, (usize)(__data_end - __data_start));
    memset(__bss_start, 0, (usize)(__bss_end - __bss_start));

    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");
    main();

    *V68_DEBUG_PUTC = 0x04;
    v68_monitor("vega68: cart returned\n");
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

void v68_reset(void) {
    *V68_IRQ_ENABLE = 0;
    *V68_IRQ_ACK = V68_IRQ_VBLANK | V68_IRQ_LINE;
    *V68_SCREEN_MODE = V68_MODE_LO;

    __asm__ volatile("move.w #0x2700, %%sr" ::: "cc");

    *V68_RESET_REASON = V68_RESET_WARM;

    __asm__ volatile("move.l #__stack_top, %sp\n\tjmp _start");
    __builtin_unreachable();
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
}
