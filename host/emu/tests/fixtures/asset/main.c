#include "v68.h"

static u8 buf[16];

static void check(const char *what, bool ok) {
    v68_puts(what);
    v68_puts(ok ? " ok\n" : " bad\n");
}

int main(void) {
    check("load", v68_asset_load("greeting.txt", buf, sizeof buf) == 5 &&
                  memcmp(buf, "hello", 6) == 0);
    check("short", v68_asset_load("blob.bin", buf, 2) == 5 && memcmp(buf, "\1\2llo", 6) == 0);
    check("vram", v68_asset_load("blob.bin", (void *)&V68_TILES[1000], 5) == 5 &&
                  V68_TILES[1000].px[0][4] == 5);
    check("missing", v68_asset_load("blob", buf, sizeof buf) == V68_FILE_NOT_FOUND && buf[0] == 1);

    return 0;
}
