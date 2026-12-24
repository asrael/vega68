#include "mem.h" // IWYU pragma: keep
#include "sys.h"

typedef struct {
    const char *name;
    const void *data;
    u32 size;
} Asset;

extern const Asset v68_assets[];
extern u8 __bss_start[], __bss_end[], __data_start[], __data_end[], __data_load[];

int main(void);

static volatile bool frame_ready;
static void (*volatile hblank_hook)(u16 line);
static void (*volatile vblank_hook)(void);

void (*v68_sound_hook)(void);

static i32 file_command(u32 cmd, const char *name, const void *buf, u32 len) {
    *V68_FILE_NAME = (u32)name;
    *V68_FILE_BUF  = (u32)buf;
    *V68_FILE_LEN  = len;
    *V68_FILE_CMD  = cmd;

    return (i32)*V68_FILE_RESULT;
}

void _start(void) {
    memcpy(__data_start, __data_load, (usize)(__data_end - __data_start));
    memset(__bss_start, 0, (usize)(__bss_end - __bss_start));

    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");
    v68_exit(main());
}

i32 v68_asset_load(const char *name, void *buf, u32 len) {
    for (const Asset *a = v68_assets; a->name; a++) {
        if (strcmp(a->name, name) != 0) continue;

        memcpy(buf, a->data, a->size < len ? a->size : len);

        return (i32)a->size;
    }

    v68_puts("asset not found: ");
    v68_puts(name);
    v68_puts("\n");

    return V68_FILE_NOT_FOUND;
}

void v68_exit(i32 code) {
    *V68_EXIT = (u16)code;

    while (true)
        __asm__ volatile("stop #0x2700" ::: "cc");
}

i32 v68_file_delete(const char *name) {
    return file_command(V68_FILE_DELETE, name, 0, 0);
}

i32 v68_file_list(char *names, u32 len) {
    return file_command(V68_FILE_LIST, 0, names, len);
}

i32 v68_file_load(const char *name, void *buf, u32 len) {
    return file_command(V68_FILE_LOAD, name, buf, len);
}

i32 v68_file_save(const char *name, const void *buf, u32 len) {
    return file_command(V68_FILE_SAVE, name, buf, len);
}

void v68_hblank(void) {
    void (*hook)(u16) = hblank_hook;

    if (hook) hook(*V68_VDP_STATUS & V68_LINE_MASK);

    *V68_IRQ_ACK = V68_IRQ_LINE;
}

void v68_hblank_enable(u16 first, u16 every, void (*hook)(u16 line)) {
    hblank_hook        = hook;
    *V68_LINE_COMPARE  = first;
    *V68_LINE_INTERVAL = every;
    *V68_IRQ_ENABLE   |= V68_IRQ_LINE;
}

char *v68_itoa(i32 n, char *buf) {
    char digits[10];
    char *p = buf;
    u32 v = n < 0 ? -(u32)n : (u32)n;
    i32 len = 0;

    do {
        digits[len++] = (char)('0' + v % 10);
        v /= 10;
    } while (v);

    if (n < 0)
        *p++ = '-';

    while (len)
        *p++ = digits[--len];

    *p = 0;

    return buf;
}

u16 v68_key(void) {
    u16 key = *V68_KEY;

    if (key)
        *V68_KEY = 0;

    return key;
}

void v68_vblank(void) {
    void (*hook)(void) = vblank_hook;

    if (hook) hook();

    frame_ready = true;
    *V68_IRQ_ACK = V68_IRQ_VBLANK;
}

void v68_vblank_enable(void (*hook)(void)) {
    vblank_hook      = hook;
    *V68_IRQ_ENABLE |= V68_IRQ_VBLANK;
}

void v68_vsync(void) {
    while (true) {
        __asm__ volatile("move.w #0x2700, %%sr" ::: "cc");

        if (frame_ready) break;

        __asm__ volatile("stop #0x2000" ::: "cc");
    }

    frame_ready = false;
    __asm__ volatile("move.w #0x2000, %%sr" ::: "cc");

    if (v68_sound_hook) v68_sound_hook();
}
