OUTPUT_ARCH(m68k)
ENTRY(_start)

MEMORY {
  ROM (rx)  : ORIGIN = 0x00000000, LENGTH = 16M
  RAM (rwx) : ORIGIN = 0x02000000, LENGTH = 4M
}

__stack_top = ORIGIN(RAM) + LENGTH(RAM);

SECTIONS {
  .vectors : {
    KEEP(*(.vectors))
    LONG(0x56363800)
    LONG(0)
  } > ROM

  .text : {
    *(.text*)
    . = ALIGN(4);
    *(.rodata*)
    . = ALIGN(4);
  } > ROM

  .data : {
    . = ALIGN(4);
    __data_start = .;
    *(.data*)
    . = ALIGN(4);
    __data_end = .;
  } > RAM AT> ROM
  __data_load = LOADADDR(.data);

  .bss (NOLOAD) : {
    . = ALIGN(4);
    __bss_start = .;
    *(.bss*)
    *(COMMON)
    . = ALIGN(4);
    __bss_end = .;
  } > RAM

  /DISCARD/ : { *(.comment) *(.note*) }

  .noinit (NOLOAD) : { *(.noinit*) } > RAM
}
