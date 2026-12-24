//*///////////////////////////////////////////////*
//                                                *
//  /\\\\\\\\\\____/\\\__/\\\__/\\\\\\\\\\        *
//  \/\\\//////____\//\\\/\\\__\/\\\//////        *
//   \/\\\\\\\\\\____\//\\\\\___\/\\\\\\\\\\      *
//    \////////\\\_____\//\\\____\////////\\\     *
//      /\\\\\\\\\\__/\\_/\\\______/\\\\\\\\\\    *
//      \//////////__\//\\\\/______\//////////    *
//                     \////                      *
//                                                *
//*///////////////////////////////////////////////*

#ifndef V68_SYS_H
#define V68_SYS_H

#include "types.h"

#define V68_VDP_STATUS    ((volatile u16 *)0xFF000000)
#define V68_IRQ_ENABLE    ((volatile u16 *)0xFF000004)
#define V68_IRQ_ACK       ((volatile u16 *)0xFF000008)
#define V68_LINE_COMPARE  ((volatile u16 *)0xFF00000C)
#define V68_LINE_INTERVAL ((volatile u16 *)0xFF000014)
#define V68_MOUSE_X       ((volatile u16 *)0xFF000108)
#define V68_MOUSE_Y       ((volatile u16 *)0xFF00010C)
#define V68_MOUSE_BTN     ((volatile u16 *)0xFF000110)
#define V68_KEY           ((volatile u16 *)0xFF000114)
#define V68_KEY_MODS      ((volatile u16 *)0xFF000118)
#define V68_PAD_1         ((volatile u16 *)0xFF000100)
#define V68_PAD_2         ((volatile u16 *)0xFF000104)
#define V68_DEBUG_PUTC    ((volatile u16 *)0xFF000200)
#define V68_EXIT          ((volatile u16 *)0xFF000304)
#define V68_FILE_NAME     ((volatile u32 *)0xFF000320)
#define V68_FILE_BUF      ((volatile u32 *)0xFF000324)
#define V68_FILE_LEN      ((volatile u32 *)0xFF000328)
#define V68_FILE_CMD      ((volatile u32 *)0xFF00032C)
#define V68_FILE_RESULT   ((volatile u32 *)0xFF000330)

#define V68_VBLANK    0x8000
#define V68_LINE_MASK 0x01FF

#define V68_IRQ_VBLANK 0x0001
#define V68_IRQ_LINE   0x0002

#define V68_FILE_LOAD   1
#define V68_FILE_SAVE   2
#define V68_FILE_LIST   3
#define V68_FILE_DELETE 4

#define V68_FILE_NO_DISK    (-1)
#define V68_FILE_BAD_NAME   (-2)
#define V68_FILE_NOT_FOUND  (-3)
#define V68_FILE_BAD_BUFFER (-4)
#define V68_FILE_FAILED     (-5)

#define V68_FILE_NAME_MAX 63

#define V68_MOUSE_L 0x0001
#define V68_MOUSE_R 0x0002

#define V68_KEY_LEFT  0x0080
#define V68_KEY_RIGHT 0x0081
#define V68_KEY_UP    0x0082
#define V68_KEY_DOWN  0x0083
#define V68_KEY_SHIFT 0x0100
#define V68_KEY_CTRL  0x0200
#define V68_KEY_ALT   0x0400

#define V68_PAD_UP     0x0001
#define V68_PAD_DOWN   0x0002
#define V68_PAD_LEFT   0x0004
#define V68_PAD_RIGHT  0x0008
#define V68_PAD_A      0x0010
#define V68_PAD_B      0x0020
#define V68_PAD_X      0x0040
#define V68_PAD_Y      0x0080
#define V68_PAD_START  0x0100
#define V68_PAD_SELECT 0x0200
#define V68_PAD_L      0x0400
#define V68_PAD_R      0x0800

extern void (*v68_sound_hook)(void);

i32 v68_asset_load(const char *name, void *buf, u32 len);
void __attribute__((noreturn)) v68_exit(i32 code);
i32 v68_file_delete(const char *name);
i32 v68_file_list(char *names, u32 len);
i32 v68_file_load(const char *name, void *buf, u32 len);
i32 v68_file_save(const char *name, const void *buf, u32 len);
void v68_hblank_enable(u16 first, u16 every, void (*hook)(u16 line));
char *v68_itoa(i32 n, char *buf);
u16 v68_key(void);
void v68_vblank_enable(void (*hook)(void));
void v68_vsync(void);

static inline void v68_puts(const char *s) {
    while (s && *s)
        *V68_DEBUG_PUTC = *s++;
}

#endif
