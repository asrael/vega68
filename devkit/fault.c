#include "sys.h"

#define LEN(a) (sizeof(a) / sizeof((a)[0]))

static u32 fault_stack[128];
static const char hex[] = "0123456789abcdef";

u32 v68_fault_regs[17];
u32 *const v68_fault_sp = fault_stack + LEN(fault_stack);

static void puthex(u32 v) {
    for (i32 i = 28; i >= 0; i -= 4)
        *V68_DEBUG_PUTC = hex[(v >> i) & 0xF];
}

void v68_fault_dump(void) {
    const volatile u16 *frame = (const volatile u16 *)v68_fault_regs[16];

    v68_puts("\nfault sr=");
    puthex(frame[0]);
    v68_puts(" pc=");
    puthex((u32)frame[1] << 16 | frame[2]);
    v68_puts(" fv=");
    puthex(frame[3]);

    for (usize i = 0; i < LEN(v68_fault_regs) - 1; i++) {
        v68_puts(i % 4 == 0 ? "\n" : " ");
        puthex(v68_fault_regs[i]);
    }

    *V68_DEBUG_PUTC = '\n';
    v68_exit(1);
}
