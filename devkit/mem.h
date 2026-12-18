#ifndef V68_MEM_H
#define V68_MEM_H

#include "types.h"

int   memcmp(const void *a, const void *b, usize n);
void *memcpy(void *dst, const void *src, usize n);
void *memmove(void *dst, const void *src, usize n);
void *memset(void *dst, int c, usize n);

#endif
