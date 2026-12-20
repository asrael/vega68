```
                                                                     /\\\\\_____/\\\\\\\\\
                                                                  /\\\\////____/\\\///////\\\
                                                                /\\\///________\/\\\_____\/\\\
     /\\\____/\\\_____/\\\\\\\\____/\\\\\\\\___/\\\\\\\\\______/\\\\\\\\\\\_____\///\\\\\\\\\/
     \//\\\__/\\\____/\\\/////\\\__/\\\////\\\_\////////\\\____/\\\\///////\\\____/\\\///////\\\
       \//\\\/\\\____/\\\\\\\\\\\__\//\\\\\\\\\___/\\\\\\\\\\__\/\\\______\//\\\__/\\\______\//\\\
         \//\\\\\____\//\\///////____\///////\\\__/\\\/////\\\__\//\\\______/\\\__\//\\\______/\\\
           \//\\\______\//\\\\\\\\\\__/\\_____\\\_\//\\\\\\\\/\\__\///\\\\\\\\\/____\///\\\\\\\\\/
             \///________\//////////__\//\\\\\\\\___\////////\//_____\/////////________\/////////
                                        \////////
```

---

**vega68** is a retro console emulator for making games using C. It imagines a mid-90s machine built around a Motorola 68040.
It's 16-bit era graphics & sound with a 32-bit CPU. Games ("carts") are small ROM images that run on Windows, macOS, and Linux.

The machine is pretty simple. The screen is 320×180 (or 640×360) with a 256-color palette, four scrolling tile planes, and 128 sprites.
Sound is eight FM voices, three square waves, a noise channel, and two sample channels. A cart gets 4 MB of RAM and up to 16 MB of ROM.

```c
#include "v68.h"

int main(void) {
    V68_PALETTE[0] = 0x102040;
    V68_PALETTE[1] = 0xFFFFFF;

    v68_canvas(0, 1);
    v68_text(112, 88, "HELLO VEGA68", 1, 1);
    v68_vblank_enable(0);

    while (true)
        v68_vsync();
}
```

## Running

You need [Rust](https://rustup.rs) and the `m68k-elf-gcc` cross-compiler. [SDL3](https://libsdl.org/) is used if it's installed; otherwise it is built from source, which needs CMake.

On macOS the compiler is `brew install m68k-elf-gcc`. For Linux and Windows there are prebuilt archives at [iratahack/m68k-elf-gcc](https://github.com/iratahack/m68k-elf-gcc/releases).

```bash
cargo xtask run hello --watch
```

This builds the `hello` cart, opens it in the emulator, and reloads it whenever you save a source file.

## Status

Early and changing. The hardware, the devkit, and the cart format can all change without notice, and there are no releases yet.
