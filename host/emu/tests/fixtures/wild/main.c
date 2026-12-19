#include "v68.h"

int main(void) {
    v68_puts("pre\n");

    *(volatile u32 *)0x00800000 = 1;

    v68_puts("post\n");

    return 0;
}
