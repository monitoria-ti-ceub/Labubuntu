//! Device Drivers

pub mod pit;
pub mod pic;

use crate::println;

pub fn init() {
    println!("    [*] Initializing PIC (Programmable Interrupt Controller)...");
    pic::init();
    
    println!("    [*] Initializing PIT (Programmable Interval Timer)...");
    pit::init();
}
