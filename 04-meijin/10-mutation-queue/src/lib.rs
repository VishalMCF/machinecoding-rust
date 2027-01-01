//! Schedule concurrent writes without letting a later request overtake a conflicting waiter.

#[derive(Default)]
pub struct Scheduler {}
impl Scheduler {
    pub fn submit(&mut self, _id: u64, _paths: &[&str]) -> Vec<u64> {
        todo!()
    }
    pub fn complete(&mut self, _id: u64) -> Vec<u64> {
        todo!()
    }
    pub fn cancel(&mut self, _id: u64) -> Vec<u64> {
        todo!()
    }
}
