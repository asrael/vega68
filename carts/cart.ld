OUTPUT_ARCH(m68k)
ENTRY(_start)

MEMORY {
  ROM (rx)  : ORIGIN = 0x01000000, LENGTH = 16M
  RAM (rwx) : ORIGIN = 0x02020000, LENGTH = 0x3E0000
}

PROVIDE(v68_reset   = 0x00000400);
PROVIDE(v68_monitor = 0x00000406);
PROVIDE(v68_vsync   = 0x0000040C);

SECTIONS {
  .v68hdr : {
    LONG(0x56363800)
    LONG(0)
    LONG(_start)
    LONG(0)
  } > ROM

  INCLUDE sections.ld

  .noinit (NOLOAD) : { *(.noinit*) } > RAM
}
