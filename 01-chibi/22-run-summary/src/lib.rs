//! Summarize the work completed during the most recent agent run.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Begin,
    Attempt,
    Tool(bool),
    End,
}
pub fn summary(_events: &[Event]) -> Option<(usize, usize, usize, bool)> {
    todo!()
}
