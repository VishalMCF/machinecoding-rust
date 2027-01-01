//! Prevent a retried client request from starting another agent run.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Receipt {
    Fresh(u64),
    Replay(u64),
    Conflict,
}
#[derive(Default)]
pub struct Book {}
impl Book {
    pub fn submit(&mut self, _conversation: u64, _token: &str, _text: &str) -> Receipt {
        todo!()
    }
}
