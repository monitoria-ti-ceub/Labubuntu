//! Kernel Memory Allocator

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::NonNull;
use spin::Mutex;

pub struct BumpAllocator {
    heap_start: usize,
    heap_end: usize,
    next: usize,
}

impl BumpAllocator {
    pub const fn new(heap_start: usize, heap_end: usize) -> Self {
        BumpAllocator {
            heap_start,
            heap_end,
            next: heap_start,
        }
    }
}

unsafe impl GlobalAlloc for Mutex<BumpAllocator> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let mut alloc = self.lock();
        let align_mask = layout.align() - 1;
        let aligned_next = (alloc.next + align_mask) & !align_mask;

        if aligned_next + layout.size() > alloc.heap_end {
            return core::ptr::null_mut();
        }

        alloc.next = aligned_next + layout.size();
        aligned_next as *mut u8
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Bump allocator não suporta dealloc
    }
}

pub struct Allocator;

impl Allocator {
    pub fn new() -> Self {
        Allocator
    }

    pub fn alloc(&self, size: usize) -> Option<NonNull<u8>> {
        unsafe {
            let ptr = libc::malloc(size);
            NonNull::new(ptr as *mut u8)
        }
    }

    pub fn dealloc(&self, ptr: NonNull<u8>) {
        unsafe {
            libc::free(ptr.as_ptr() as *mut core::ffi::c_void);
        }
    }
}
