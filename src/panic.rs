//! Panic Handler

use core::panic::PanicInfo;
use crate::println;

#[panic_handler]
pub fn panic(info: &PanicInfo) -> ! {
    println!("\n╔════════════════════════════════════════╗");
    println!("║         KERNEL PANIC OCCURRED          ║");
    println!("╚════════════════════════════════════════╝\n");

    if let Some(location) = info.location() {
        println!(
            "panicked at '{}', {}:{}:{}",
            info.message().unwrap_or(&"unknown"),
            location.file(),
            location.line(),
            location.column()
        );
    } else {
        println!("panicked at '{}'", info.message().unwrap_or(&"unknown"));
    }

    println!("\nSystem halted.");
    loop {
        unsafe { x86_64::instructions::hlt(); }
    }
}
