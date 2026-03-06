//! File System

pub mod ramdisk;
pub mod inode;

pub use ramdisk::*;
pub use inode::*;

use crate::println;

pub fn init() {
    println!("    [*] Initializing ramdisk filesystem...");
    ramdisk::init();
}
