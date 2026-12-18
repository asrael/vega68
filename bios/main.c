#include "bios.h"
#include "gfx.h"
#include "sys.h"

#define V68_CART  ((volatile u8 *)0x01000000)
#define V68_MAGIC 0x56363800

void v68_hblank(void) {
    void (*hook)(u16) = V68_SYS->hblank;

    if (hook) hook(*V68_VDP_STATUS & V68_LINE_MASK);

    *V68_IRQ_ACK = V68_IRQ_LINE;
}

void __attribute__((noreturn)) v68_reset(void) {
    *V68_IRQ_ENABLE = 0;
    *V68_IRQ_ACK = V68_IRQ_VBLANK | V68_IRQ_LINE;
    *V68_SCREEN_MODE = V68_MODE_LO;

    __asm__ volatile("move.w #0x2700, %%sr" ::: "cc");

    *V68_RESET_REASON = V68_RESET_WARM;

    __asm__ volatile("move.l #__stack_top, %sp\n\tjmp _start");
    __builtin_unreachable();
}

void v68_vblank(void) {
    void (*hook)(void) = V68_SYS->vblank;

    if (hook) hook();

    V68_SYS->frame_ready = true;
    *V68_IRQ_ACK = V68_IRQ_VBLANK;
}

void v68_vsync(void) {
    while (true) {
        __asm__ volatile("move.w #0x2700, %%sr" ::: "cc");

        if (V68_SYS->frame_ready) break;

        __asm__ volatile("stop #0x2000" ::: "cc");
    }

    V68_SYS->frame_ready = false;
    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");
}

void main(void) {
    const volatile u32 *header = (const volatile u32 *)V68_CART;

    V68_SYS->hblank = 0;
    V68_SYS->vblank = 0;
    V68_SYS->frame_ready = false;

    if (header[0] != V68_MAGIC || header[1] != 0) v68_monitor("vega68: no cart\n");

    u32 entry = header[2];

    if (!entry) v68_monitor("vega68: no cart\n");

    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");
    ((void (*)(void))entry)();

    *V68_DEBUG_PUTC = 0x04;
    v68_monitor("vega68: cart returned\n");
}
