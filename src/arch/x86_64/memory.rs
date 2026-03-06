//! x86_64 Memory layout

pub const KERNEL_BASE: u64 = 0xFFFF800000000000;
pub const KERNEL_HEAP_BASE: u64 = KERNEL_BASE + 0x10000000;
pub const KERNEL_HEAP_SIZE: usize = 0x40000; // 256 KB

pub const USER_BASE: u64 = 0x0000000000001000;
pub const USER_STACK_TOP: u64 = 0x00007FFFFFFDE000;
pub const USER_STACK_SIZE: usize = 0x100000; // 1 MB

pub const PAGE_SIZE: usize = 4096;
