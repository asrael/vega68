#include "v68.h"

static u32 sentinel __attribute__((section(".noinit")));
static volatile u32 word = 0x12345678;
static volatile u8 odd[3] = { 1, 2, 3 };
static volatile u32 blank;
static volatile u8 tail[5];

static bool fresh(void) {
    return word == 0x12345678 && odd[0] == 1 && odd[1] == 2 && odd[2] == 3 && blank == 0 &&
           tail[0] == 0 && tail[4] == 0;
}

int main(void) {
    v68_puts(fresh() ? "fresh\n" : "stale\n");
    v68_puts(sentinel == 0xC0FFEE ? "kept\n" : "cold\n");

    sentinel = 0xC0FFEE;
    word = 0;
    odd[2] = 0;
    blank = 0xFFFFFFFF;
    tail[4] = 0xFF;

    return 0;
}
