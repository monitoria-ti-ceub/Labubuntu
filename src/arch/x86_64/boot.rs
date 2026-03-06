//! x86_64 Boot stage

#[repr(C)]
pub struct BootInfo {
    pub magic: u32,
    pub memory_map_addr: u32,
    pub memory_map_length: u32,
}

/// Retorna informações sobre e820 memory map
pub fn get_boot_magic() -> u32 {
    0x36d76289 // Multiboot2 magic
}
