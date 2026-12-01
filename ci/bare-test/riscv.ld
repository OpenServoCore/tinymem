ENTRY(_start)
MEMORY { RAM : ORIGIN = 0x80000000, LENGTH = 16M }
SECTIONS
{
    .text : { *(.text.start) *(.text .text.*) } > RAM
    .rodata : { *(.rodata .rodata.* .srodata .srodata.*) } > RAM
    .data : { *(.data .data.* .sdata .sdata.*) } > RAM
    .bss (NOLOAD) : { *(.bss .bss.* .sbss .sbss.*) } > RAM
    . = ALIGN(16) + 0x10000;
    __stack_top = .;
    /DISCARD/ : { *(.eh_frame .eh_frame.*) }
}
