//! Coordinate cancellation across a changing tree of foreground and detached agent tasks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    Running,
    Cancelling,
    Done,
}
#[derive(Default)]
pub struct Tree {}
impl Tree {
    pub fn spawn(&mut self, _id: u64, _parent: Option<u64>, _detached: bool) -> bool {
        todo!()
    }
    pub fn abort(&mut self, _id: u64) -> Vec<u64> {
        todo!()
    }
    pub fn finish(&mut self, _id: u64) -> bool {
        todo!()
    }
    pub fn state(&self, _id: u64) -> Option<State> {
        todo!()
    }
}
