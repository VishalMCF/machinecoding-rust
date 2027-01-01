//! Reserve a shared conversation budget before dispatching parallel model calls.

pub struct Budget {}
impl Budget {
    pub fn new(_total: u64) -> Self {
        todo!()
    }
    pub fn reserve(&mut self, _id: u64, _max: u64) -> bool {
        todo!()
    }
    pub fn settle(&mut self, _id: u64, _actual: u64) -> bool {
        todo!()
    }
    pub fn cancel(&mut self, _id: u64) -> bool {
        todo!()
    }
    pub fn available(&self) -> u64 {
        todo!()
    }
}
