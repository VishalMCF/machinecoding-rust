//! Route a published event to matching listener IDs in registration order.

#[derive(Default)]
pub struct Hub {}
impl Hub {
    pub fn on(&mut self, _id: u64, _channel: &str, _once: bool) -> bool {
        todo!()
    }
    pub fn off(&mut self, _id: u64) -> bool {
        todo!()
    }
    pub fn emit(&mut self, _channel: &str) -> Vec<u64> {
        todo!()
    }
}
