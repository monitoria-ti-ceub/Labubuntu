; Bootloader x86_64 para LABUBUNTU
; Multiboot2 compliant bootloader

MBALIGN   equ 1<<0
MEMINFO   equ 1<<1
MAGIC     equ 0x1BADB002
CHECKSUM  equ -(MAGIC + MEMINFO)

section .multiboot
align 4
    dd MAGIC
    dd MEMINFO
    dd CHECKSUM

section .bss
align 16
stack_bottom:
    resb 16384
stack_top:

section .text
extern kernel_main
global boot64

boot64:
    mov rsp, stack_top
    mov rdi, rbx          ; bootloader magic
    mov rsi, rdx          ; bootloader info pointer
    
    ; Habilitar SSE
    mov rax, cr0
    and rax, ~(1 << 2)
    or rax, (1 << 1)
    mov cr0, rax
    
    mov rax, cr4
    or rax, (3 << 9)
    mov cr4, rax
    
    ; Chamar kernel_main
    call kernel_main
    
    ; Hang
    cli
.hang:
    hlt
    jmp .hang
