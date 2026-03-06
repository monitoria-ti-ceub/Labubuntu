//! Process Structure

use x86_64::VirtAddr;

#[derive(Clone, Copy)]
pub enum ProcessState {
    Created,
    Ready,
    Running,
    Blocked,
    Terminated,
}

#[derive(Clone, Copy)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub state: ProcessState,
    pub stack_base: u64,
    pub entry_point: u64,
    pub page_table: u64,
}

impl Process {
    pub fn new(pid: u32) -> Self {
        Process {
            pid,
            ppid: 0,
            state: ProcessState::Created,
            stack_base: 0x0000400000,
            entry_point: 0x0000401000,
            page_table: 0,
        }
    }

    pub fn set_state(&mut self, state: ProcessState) {
        self.state = state;
    }
}

pub struct ProcessContext {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub rsp: u64,
    pub rip: u64,
}

impl ProcessContext {
    pub fn new() -> Self {
        ProcessContext {
            rax: 0, rbx: 0, rcx: 0, rdx: 0,
            rsi: 0, rdi: 0, rbp: 0, rsp: 0, rip: 0,
        }
    }
}
