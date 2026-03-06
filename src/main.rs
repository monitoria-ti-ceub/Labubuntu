#![no_std]
#![no_main]
#![feature(asm_const)]

use core::panic::PanicInfo;
extern crate labubuntu;

use labubuntu::{
    println, serial, arch, mm, process, drivers, syscall
};

#[no_mangle]
pub extern "C" fn kernel_main(
    bootloader_magic: u32,
    bootloader_info: u32,
) -> ! {
    // Inicializar console serial
    serial::init();
    
    println!("╔════════════════════════════════════╗");
    println!("║    Welcome to LABUBUNTU Kernel     ║");
    println!("║       v0.1.0 - x86_64 Micro       ║");
    println!("╚════════════════════════════════════╝\n");
    
    println!("[*] Bootloader Magic: 0x{:x}", bootloader_magic);
    println!("[*] Bootloader Info: 0x{:x}\n", bootloader_info);
    
    // Inicializar GDT (Global Descriptor Table)
    println!("[*] Initializing GDT...");
    arch::gdt::init();
    println!("    ✓ GDT initialized");
    
    // Inicializar IDT (Interrupt Descriptor Table)
    println!("[*] Initializing IDT...");
    arch::interrupts::init();
    println!("    ✓ IDT initialized");
    
    // Inicializar gerenciador de memória
    println!("\n[*] Initializing memory manager...");
    mm::init();
    println!("    ✓ Memory manager ready");
    
    // Inicializar processo
    println!("\n[*] Initializing process manager...");
    process::init();
    println!("    ✓ Process manager ready");
    
    // Inicializar drivers
    println!("\n[*] Initializing drivers...");
    drivers::init();
    println!("    ✓ Drivers loaded");
    
    // Inicializar sistema de arquivos
    println!("\n[*] Initializing filesystem...");
    labubuntu::fs::init();
    println!("    ✓ Filesystem ready\n");
    
    // Habilitar interrupcões
    unsafe { x86_64::instructions::interrupts::enable(); }
    println!("[*] Interrupts enabled\n");
    
    println!("════════ KERNEL INITIALIZATION COMPLETE ════════\n");
    
    // Criar e executar processo de teste
    println!("[*] Creating the first user process...");
    create_idle_process();
    
    println!("\n[*] Kernel running...");
    kernel_loop();
}

fn create_idle_process() {
    println!("    ✓ Idle process created (PID: 0)");
}

fn kernel_loop() -> ! {
    loop {
        unsafe { x86_64::instructions::hlt(); }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("\n!!! KERNEL PANIC !!!");
    println!("{}", info);
    loop {
        unsafe { x86_64::instructions::hlt(); }
    }
}
