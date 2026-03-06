//! Process Management

pub mod scheduler;
pub mod process;
pub mod task;

pub use scheduler::*;
pub use process::*;
pub use task::*;

use spin::Mutex;

pub static PROCESS_TABLE: Mutex<ProcessTable> = Mutex::new(ProcessTable::new());

pub struct ProcessTable {
    processes: [Option<Process>; 256],
    next_pid: u32,
}

impl ProcessTable {
    pub const fn new() -> Self {
        const INIT: Option<Process> = None;
        ProcessTable {
            processes: [INIT; 256],
            next_pid: 1,
        }
    }

    pub fn create(&mut self) -> Option<u32> {
        for i in 0..256 {
            if self.processes[i].is_none() {
                let pid = self.next_pid;
                self.next_pid += 1;
                self.processes[i] = Some(Process::new(pid));
                return Some(pid);
            }
        }
        None
    }
}

/// Inicializar gerenciador de processos
pub fn init() {
    let mut table = PROCESS_TABLE.lock();
    if let Some(pid) = table.create() {
        crate::println!("    [*] Idle process created (PID: {})", pid);
    }
}
