//! System Call Dispatcher

use super::*;
use crate::println;

pub fn dispatch_syscall(number: u64, ctx: &SyscallContext) -> u64 {
    match number {
        SYS_WRITE => sys_write(ctx),
        SYS_EXIT => sys_exit(ctx),
        SYS_GETPID => sys_getpid(ctx),
        _ => {
            println!("[SYSCALL] Unknown syscall: {}", number);
            -1i64 as u64
        }
    }
}

fn sys_write(ctx: &SyscallContext) -> u64 {
    let _fd = ctx.rdi;
    let buf = ctx.rsi as *const u8;
    let count = ctx.rdx;

    unsafe {
        for i in 0..count {
            crate::serial::SERIAL1.lock().write(*buf.add(i) as char).ok();
        }
    }

    count as u64
}

fn sys_exit(_ctx: &SyscallContext) -> u64 {
    // Terminar processo
    loop {
        unsafe { x86_64::instructions::hlt(); }
    }
}

fn sys_getpid(_ctx: &SyscallContext) -> u64 {
    1 // Return PID 1 for now
}
