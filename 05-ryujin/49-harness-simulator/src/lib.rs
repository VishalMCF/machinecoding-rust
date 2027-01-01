//! Build a deterministic test harness that reproduces races between model completions, timeouts and cancellation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub attempts: Vec<(u64, bool)>,
    pub timeout: u64,
    pub cancel: Option<u64>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Start(usize, usize),
    Success(usize),
    Failed(usize),
    Retry(usize),
    Cancel(usize),
}
pub fn simulate(_jobs: &[Job], _width: usize) -> Vec<(u64, Event)> {
    todo!()
}
