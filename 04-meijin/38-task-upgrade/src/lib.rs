//! Upgrade persisted agent tasks when a registry changes versions.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub kind: String,
    pub version: u32,
    pub payload: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Missing,
    TooNew,
    Blocked(u32),
    Ready(u32, String),
}
pub fn upgrade(
    _tasks: &[Task],
    _registry: &[(&str, u32)],
    _steps: &[(&str, u32, fn(&str) -> Option<String>)],
) -> Vec<Status> {
    todo!()
}
