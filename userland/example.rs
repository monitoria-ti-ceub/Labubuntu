/// Example: Simple "Hello World" Kernel Program

#[no_mangle]
pub extern "C" fn user_main() {
    // This would be loaded and executed by the kernel
    loop { }
}

// Assembly entry point for user programs
// Users programs would be compiled with this as entry:
// gcc -nostdlib -entry user_main -o program.elf program.c

/*
   User program execution flow:

   1. Kernel loads ELF binary from ramdisk
   2. Creates new process with memory space
   3. Maps text segment (code) as executable
   4. Maps data segment as writable
   5. Sets up stack
   6. Jumps to entry point in ring 3 (user mode)
   7. Program runs: syscalls back to kernel for I/O
   8. Program calls sys_exit, kernel terminates process
*/
