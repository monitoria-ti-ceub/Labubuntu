//! Process Scheduler

use crate::process::Process;

pub struct RoundRobinScheduler {
    time_slice: u32,
    current_process: Option<u32>,
}

impl RoundRobinScheduler {
    pub fn new(time_slice: u32) -> Self {
        RoundRobinScheduler {
            time_slice,
            current_process: None,
        }
    }

    pub fn schedule(&mut self) {
        // Implementar algoritmo Round-Robin
    }

    pub fn next_process(&mut self) -> Option<Process> {
        None
    }
}

lazy_static::lazy_static! {
    static ref SCHEDULER: spin::Mutex<RoundRobinScheduler> = {
        spin::Mutex::new(RoundRobinScheduler::new(10))
    };
}

pub fn reschedule() {
    let mut sched = SCHEDULER.lock();
    sched.schedule();
}
