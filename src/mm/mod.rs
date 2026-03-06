//! Memory Management

pub mod allocator;
pub mod paging;
pub mod heap;

pub use allocator::*;
pub use paging::*;
pub use heap::*;

/// Inicializar o gerenciador de memória
pub fn init() {
    paging::init();
    heap::init();
}
