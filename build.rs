// LABUBUNTU - Build script
use std::env;
use std::path::PathBuf;

fn main() {
    // Get source root
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    
    // Linker script
    let linker_script = root.join("bootloader/kernel.ld");
    println!("cargo:rustc-link-arg=-T{}", linker_script.display());
    
    // Bootloader object
    let boot_asm = root.join("bootloader/boot.asm");
    println!("cargo:rerun-if-changed={}", boot_asm.display());
    
    // x86_64 flags
    println!("cargo:rustc-link-arg=-zmax-page-size=0x1000");
    println!("cargo:rustc-link-arg=-zcommon-page-size=0x1000");
    
    // Output directory
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rustc-env=KERNEL_BUILD_DIR={}", out_dir.display());
}
