//! Kernel Heap Management

use crate::arch::x86_64::memory::*;
use spin::Mutex;

pub struct Heap {
    base: u64,
    size: usize,
    used: usize,
}

impl Heap {
    pub const fn new(base: u64, size: usize) -> Self {
        Heap {
            base,
            size,
            used: 0,
        }
    }

    pub fn available(&self) -> usize {
        self.size - self.used
    }

    pub fn alloc(&mut self, size: usize, align: usize) -> Option<u64> {
        let aligned_used = ((self.used + align - 1) / align) * align;
        
        if aligned_used + size <= self.size {
            let ptr = self.base + aligned_used as u64;
            self.used = aligned_used + size;
            Some(ptr)
        } else {
            None
        }
    }
}

lazy_static::lazy_static! {
    static ref KERNEL_HEAP: Mutex<Heap> = {
        Mutex::new(Heap::new(KERNEL_HEAP_BASE, KERNEL_HEAP_SIZE))
    };
}

pub fn init() {
    let heap = KERNEL_HEAP.lock();
    crate::println!("    [*] Kernel Heap: 0x{:x} - 0x{:x} ({}KB)",
        heap.base, 
        heap.base + heap.size as u64,
        heap.size / 1024
    );
}

pub fn alloc_kernel(size: usize) -> Option<u64> {
    KERNEL_HEAP.lock().alloc(size, 8)
}
