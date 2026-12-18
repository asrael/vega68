#include "mem.h" // IWYU pragma: keep

extern u8 __bss_end[], __bss_start[], __data_end[], __data_load[], __data_start[];

void main(void);

void _start(void) {
    memcpy(__data_start, __data_load, (usize)(__data_end - __data_start));
    memset(__bss_start, 0, (usize)(__bss_end - __bss_start));

    main();
}
