//*/////////////////////////////////////////////////////////////*
//                                                              *
//   /\\\\\__/\\\\\_______/\\\\\\\\_____/\\\\\__/\\\\\          *
//  /\\\///\\\\\///\\\___/\\\/////\\\__/\\\///\\\\\///\\\       *
//  \/\\\_\//\\\__\/\\\__/\\\\\\\\\\\__\/\\\_\//\\\__\/\\\      *
//   \/\\\__\/\\\__\/\\\_\//\\///////___\/\\\__\/\\\__\/\\\     *
//    \/\\\__\/\\\__\/\\\__\//\\\\\\\\\\_\/\\\__\/\\\__\/\\\    *
//     \///___\///___\///____\//////////__\///___\///___\///    *
//                                                              *
//*/////////////////////////////////////////////////////////////*

#ifndef V68_MEM_H
#define V68_MEM_H

#include "types.h"

int   memcmp(const void *a, const void *b, usize n);
void *memcpy(void *dst, const void *src, usize n);
void *memmove(void *dst, const void *src, usize n);
void *memset(void *dst, int c, usize n);
int   strcmp(const char *a, const char *b);
char *strcpy(char *dst, const char *src);
usize strlen(const char *s);

#endif
