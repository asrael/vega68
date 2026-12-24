#include "v68.h"

static const u8 art[5] = { 1, 2, 3, 4, 5 };
static u8 buf[64];
static char names[64];

static void check(const char *what, bool ok) {
    v68_puts(what);
    v68_puts(ok ? " ok\n" : " bad\n");
}

int main(void) {
    check("none", v68_file_load("art.bin", buf, sizeof buf) == V68_FILE_NOT_FOUND);
    check("save", v68_file_save("art.bin", art, sizeof art) == 5);
    check("load", v68_file_load("art.bin", buf, sizeof buf) == 5 &&
                  memcmp(buf, art, 5) == 0 && buf[5] == 0);

    buf[1] = 9;
    check("short", v68_file_load("art.bin", buf, 1) == 5 && buf[0] == 1 && buf[1] == 9);
    check("host", v68_file_load("host.bin", buf, sizeof buf) == 3 && memcmp(buf, "abc", 3) == 0);
    check("list", v68_file_list(names, sizeof names) == 17 &&
                  memcmp(names, "art.bin\0host.bin\0", 17) == 0);
    check("vram", v68_file_load("art.bin", (void *)&V68_TILES[1000], 5) == 5 &&
                  V68_TILES[1000].px[0][4] == 5);

    check("delete", v68_file_save("gone.bin", art, 5) == 5 && v68_file_delete("gone.bin") == 0 &&
                    v68_file_load("gone.bin", buf, 5) == V68_FILE_NOT_FOUND &&
                    v68_file_delete("gone.bin") == V68_FILE_NOT_FOUND);

    check("escape", v68_file_delete("../keep.bin") == V68_FILE_BAD_NAME &&
                    v68_file_save("../out.bin", art, 5) == V68_FILE_BAD_NAME &&
                    v68_file_save("a/out.bin", art, 5) == V68_FILE_BAD_NAME &&
                    v68_file_save(".out.bin", art, 5) == V68_FILE_BAD_NAME &&
                    v68_file_save("", art, 5) == V68_FILE_BAD_NAME);
    check("rom", v68_file_load("art.bin", (void *)0x1000, 5) == V68_FILE_BAD_BUFFER);
    check("wild", v68_file_save("wild.bin", (const void *)0x01000000, 5) == V68_FILE_BAD_BUFFER);

    return 0;
}
