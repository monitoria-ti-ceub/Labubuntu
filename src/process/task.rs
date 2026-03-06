//! Task/Thread Management

#[derive(Clone, Copy)]
pub struct Task {
    pub tid: u32,
    pub pid: u32,
    pub stack_pointer: u64,
    pub instruction_pointer: u64,
}

impl Task {
    pub fn new(tid: u32, pid: u32) -> Self {
        Task {
            tid,
            pid,
            stack_pointer: 0,
            instruction_pointer: 0,
        }
    }
}

pub struct TaskManager {
    tasks: [Option<Task>; 1024],
}

impl TaskManager {
    pub fn new() -> Self {
        TaskManager {
            tasks: [None; 1024],
        }
    }

    pub fn create(&mut self, pid: u32) -> Option<u32> {
        for i in 0..1024 {
            if self.tasks[i].is_none() {
                self.tasks[i] = Some(Task::new(i as u32, pid));
                return Some(i as u32);
            }
        }
        None
    }
}
