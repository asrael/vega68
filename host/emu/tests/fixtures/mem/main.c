#include "v68.h"

#define N 64

typedef struct {
    u8 bytes[300];
} Block;

static u8 buf[N];
static u8 src[N];
static Block from;
static Block to;

static void ramp(u8 *p, i32 n) {
    for (i32 i = 0; i < n; i++)
        p[i] = (u8)(i + 1);
}

static void report(const char *name, bool ok) {
    v68_puts(name);
    v68_puts(ok ? " ok\n" : " bad\n");
}

static bool holds(i32 lo, i32 hi, i32 shift, i32 fill, i32 rest) {
    for (i32 i = 0; i < N; i++) {
        i32 moved = fill >= 0 ? fill : i + shift + 1;
        i32 kept  = rest >= 0 ? rest : i + 1;

        if (buf[i] != (u8)(i >= lo && i < hi ? moved : kept)) return false;
    }

    return true;
}

static bool sets(void) {
    ramp(buf, N);

    return memset(buf + 3, 0xAB, 37) == buf + 3 && holds(3, 40, 0, 0xAB, -1);
}

static bool copies(void) {
    ramp(src, N);
    memset(buf, 0, N);

    return memcpy(buf + 5, src + 2, 39) == buf + 5 && holds(5, 44, -3, -1, 0);
}

static bool moves(void) {
    ramp(buf, N);
    memmove(buf + 2, buf + 5, 30);

    if (!holds(2, 32, 3, -1, -1)) return false;

    ramp(buf, N);
    memmove(buf + 4, buf + 5, 30);

    if (!holds(4, 34, 1, -1, -1)) return false;

    ramp(buf, N);

    return memmove(buf + 5, buf + 2, 30) == buf + 5 && holds(5, 35, -3, -1, -1);
}

static bool compares(void) {
    const u8 high[1] = { 0x80 };
    const u8 low[1]  = { 0x7F };

    return memcmp("abc", "abc", 3) == 0 && memcmp("abc", "abd", 3) < 0 &&
           memcmp("abd", "abc", 3) > 0 && memcmp("abc", "abd", 2) == 0 &&
           memcmp("a", "b", 0) == 0 && memcmp(high, low, 1) > 0;
}

static bool compares_strings(void) {
    return strcmp("abc", "abc") == 0 && strcmp("", "") == 0 && strcmp("abc", "abd") < 0 &&
           strcmp("abd", "abc") > 0 && strcmp("ab", "abc") < 0 && strcmp("abc", "ab") > 0 &&
           strcmp("ab\0x", "ab\0y") == 0 && strcmp("\x80", "\x7F") > 0;
}

static bool copies_strings(void) {
    char text[] = "......";

    return strcpy(text, "abc") == text && memcmp(text, "abc\0..", sizeof text) == 0 &&
           strcpy(text, "") == text && memcmp(text, "\0bc\0..", sizeof text) == 0;
}

static bool measures_strings(void) {
    return strlen("") == 0 && strlen("abc") == 3 && strlen("ab\0c") == 2;
}

static bool assigns(void) {
    ramp(from.bytes, sizeof from.bytes);
    to = from;

    for (usize i = 0; i < sizeof to.bytes; i++)
        if (to.bytes[i] != (u8)(i + 1)) return false;

    return true;
}

static __attribute__((noinline)) void scribble(void) {
    volatile u8 junk[400];

    for (usize i = 0; i < sizeof junk; i++)
        junk[i] = 0xFF;
}

static __attribute__((noinline)) bool zeroes(void) {
    u8 local[300] = { 0 };
    volatile u8 *p = local;

    for (usize i = 0; i < sizeof local; i++)
        if (p[i]) return false;

    return true;
}

int main(void) {
    report("memset", sets());
    report("memcpy", copies());
    report("memmove", moves());
    report("memcmp", compares());
    report("strcmp", compares_strings());
    report("strcpy", copies_strings());
    report("strlen", measures_strings());
    report("struct", assigns());

    scribble();
    report("zero", zeroes());

    return 0;
}
