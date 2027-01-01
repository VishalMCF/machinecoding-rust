//! Suspend sensitive calls until the user responds or the deadline passes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Resume(u64),
    Deny(u64),
}
#[derive(Default)]
pub struct Desk {}
impl Desk {
    pub fn park(&mut self, _id: u64, _deadline: u64) -> bool {
        todo!()
    }
    pub fn resolve(&mut self, _id: u64, _allow: bool) -> Option<Action> {
        todo!()
    }
    pub fn advance(&mut self, _now: u64) -> Vec<u64> {
        todo!()
    }
}
