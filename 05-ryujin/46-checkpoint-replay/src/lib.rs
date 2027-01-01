//! Recover a model turn from its durable event history without trusting volatile progress.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Begin(u32),
    Delta(u32, String),
    Fail(u32),
    Commit(u32),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Start(u32),
    Answer(String),
    Repair(Event, Option<u32>),
    Exhausted,
}
pub fn recover(_history: &[Event], _limit: u32) -> Result<Plan, usize> {
    todo!()
}
