//! Thread-safe runtime scheduling primitives for future INNELI async integration.
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Queued,
    Running,
    Completed,
    Failed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub label: String,
    pub state: TaskState,
}
#[derive(Debug, Default)]
struct SchedulerState {
    next_id: u64,
    queue: VecDeque<Task>,
    active: usize,
}
#[derive(Debug, Clone, Default)]
pub struct Scheduler {
    state: Arc<Mutex<SchedulerState>>,
}
impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn spawn(&self, label: impl Into<String>) -> Result<u64, &'static str> {
        let mut state = self.state.lock().map_err(|_| "scheduler lock poisoned")?;
        state.next_id = state.next_id.checked_add(1).ok_or("task id exhausted")?;
        let id = state.next_id;
        state.queue.push_back(Task {
            id,
            label: label.into(),
            state: TaskState::Queued,
        });
        Ok(id)
    }
    pub fn next_task(&self) -> Result<Option<Task>, &'static str> {
        let mut state = self.state.lock().map_err(|_| "scheduler lock poisoned")?;
        let task = state.queue.pop_front();
        if task.is_some() {
            state.active += 1;
        }
        Ok(task.map(|mut t| {
            t.state = TaskState::Running;
            t
        }))
    }
    pub fn complete_one(&self) -> Result<(), &'static str> {
        let mut state = self.state.lock().map_err(|_| "scheduler lock poisoned")?;
        state.active = state
            .active
            .checked_sub(1)
            .ok_or("no running task to complete")?;
        Ok(())
    }
    pub fn queued(&self) -> Result<usize, &'static str> {
        Ok(self
            .state
            .lock()
            .map_err(|_| "scheduler lock poisoned")?
            .queue
            .len())
    }
    pub fn active(&self) -> Result<usize, &'static str> {
        Ok(self
            .state
            .lock()
            .map_err(|_| "scheduler lock poisoned")?
            .active)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schedules_tasks_fifo() {
        let s = Scheduler::new();
        let a = s.spawn("a").unwrap();
        let b = s.spawn("b").unwrap();
        assert_eq!(s.next_task().unwrap().unwrap().id, a);
        assert_eq!(s.next_task().unwrap().unwrap().id, b);
        assert_eq!(s.active().unwrap(), 2);
        s.complete_one().unwrap();
        assert_eq!(s.active().unwrap(), 1);
    }
    #[test]
    fn empty_scheduler_returns_none() {
        assert!(Scheduler::new().next_task().unwrap().is_none());
    }
}
