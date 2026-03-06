//! System Calls

pub mod call_numbers;
pub mod dispatch;

pub use call_numbers::*;
pub use dispatch::*;

#[repr(C)]
pub struct SyscallContext {
    pub rax: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub r10: u64,
    pub r8: u64,
    pub r9: u64,
}

pub type SyscallHandler = fn(&SyscallContext) -> u64;

pub fn handle_syscall(ctx: &SyscallContext) -> u64 {
    dispatch::dispatch_syscall(ctx.rax, ctx)
}
