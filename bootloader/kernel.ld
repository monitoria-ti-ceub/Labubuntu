/* Linker script para o kernel LABUBUNTU x86_64 */

ENTRY(boot64)

SECTIONS {
    . = 0xFFFF800000000000;
    
    .text ALIGN(0x1000) : AT(ADDR(.text) - 0xFFFF800000000000) {
        *(.text.boot)
        *(.text)
        *(.text.*)
    }
    
    .rodata ALIGN(0x1000) : AT(ADDR(.rodata) - 0xFFFF800000000000) {
        *(.rodata)
        *(.rodata.*)
    }
    
    .data ALIGN(0x1000) : AT(ADDR(.data) - 0xFFFF800000000000) {
        *(.data)
        *(.data.*)
    }
    
    .bss ALIGN(0x1000) : AT(ADDR(.bss) - 0xFFFF800000000000) {
        *(.bss)
        *(.bss.*)
        *(COMMON)
    }
}
