#include "mem.h"

__attribute__((used)) int memcmp(const void *a, const void *b, usize n) {
    const u8 *x = a;
    const u8 *y = b;

    for (; n; n--, x++, y++)
        if (*x != *y) return *x - *y;

    return 0;
}

__attribute__((used)) void *memcpy(void *dst, const void *src, usize n) {
    u8 *d = dst;
    const u8 *s = src;

    for (; n >= 4; n -= 4, d += 4, s += 4)
        *(u32 *)d = *(const u32 *)s;

    while (n--)
        *d++ = *s++;

    return dst;
}

__attribute__((used)) void *memmove(void *dst, const void *src, usize n) {
    u8 *d = dst;
    const u8 *s = src;

    if (d <= s) return memcpy(dst, src, n);

    while (n--)
        d[n] = s[n];

    return dst;
}

__attribute__((used)) void *memset(void *dst, int c, usize n) {
    u8 *d = dst;
    u32 quad = (u8)c * 0x01010101u;

    for (; n >= 4; n -= 4, d += 4)
        *(u32 *)d = quad;

    while (n--)
        *d++ = (u8)c;

    return dst;
}

int strcmp(const char *a, const char *b) {
    while (*a && *a == *b) a++, b++;

    return (u8)*a - (u8)*b;
}

char *strcpy(char *dst, const char *src) {
    char *d = dst;

    while ((*d++ = *src++));

    return dst;
}

usize strlen(const char *s) {
    usize n = 0;

    while (s[n]) n++;

    return n;
}
