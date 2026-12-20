//*/////////////////////////////////////////////////////////////////////*
//                                                                      *
//                                               /\\\                   *
//                                               \/\\\                  *
//                                      /\\\______\/\\\                 *
//   /\\\\\__/\\\\\____/\\\\\\\\\_____/\\\\\\\\\\\_\/\\\                *
//  /\\\///\\\\\///\\\_\////////\\\___\////\\\////__\/\\\\\\\\\\        *
//  \/\\\_\//\\\__\/\\\___/\\\\\\\\\\_____\/\\\______\/\\\/////\\\      *
//   \/\\\__\/\\\__\/\\\__/\\\/////\\\_____\/\\\_/\\__\/\\\___\/\\\     *
//    \/\\\__\/\\\__\/\\\_\//\\\\\\\\/\\____\//\\\\\___\/\\\___\/\\\    *
//     \///___\///___\///___\////////\//______\/////____\///____\///    *
//                                                                      *
//*/////////////////////////////////////////////////////////////////////*

#ifndef V68_MATH_H
#define V68_MATH_H

#include "types.h"

static inline i32 v68_abs(i32 v) {
    return v < 0 ? -v : v;
}

static inline i32 v68_clamp(i32 v, i32 lo, i32 hi) {
    return v < lo ? lo : v > hi ? hi : v;
}

static inline i32 v68_divs(i64 n, i32 d) {
    i32 hi = (i32)(n >> 32);
    i32 lo = (i32)n;

    __asm__("divs.l %2,%0:%1" : "+d"(hi), "+d"(lo) : "d"(d) : "cc");

    return lo;
}

static inline i32 v68_fsin(u32 a) {
    i32 half = (i32)(a & 511);
    i32 y = half * (512 - half);

    return (a & 512) ? -y : y;
}

static inline i32 v68_fcos(u32 a) {
    return v68_fsin(a + 256);
}

static inline i32 v68_max(i32 a, i32 b) {
    return a > b ? a : b;
}

static inline i32 v68_min(i32 a, i32 b) {
    return a < b ? a : b;
}

static inline u32 v68_rand(u32 seed) {
    u32 state = seed;

    state ^= state << 13;
    state ^= state >> 17;
    state ^= state << 5;

    return state;
}

#endif
