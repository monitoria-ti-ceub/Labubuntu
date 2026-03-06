#![no_std]
#![feature(asm_const)]
#![feature(associated_type_defaults)]

pub mod arch;
pub mod drivers;
pub mod mm;
pub mod process;
pub mod fs;
pub mod syscall;
pub mod serial;
pub mod panic;

pub use arch::*;
pub use drivers::*;
pub use mm::*;
pub use process::*;
pub use fs::*;
pub use syscall::*;

/// Macro para imprimir mensagens no serial
#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {
        $crate::serial::_print(format_args!($($arg)*))
    };
}

/// Macro para imprimir sem newline
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::serial::_print(format_args!($($arg)*))
    };
}

/// Macro para debug
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        $crate::println!($($arg)*)
    };
}
