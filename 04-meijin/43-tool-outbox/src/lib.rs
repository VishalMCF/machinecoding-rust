//! Deliver committed tool calls to a worker and recover unacknowledged calls after a restart.

#[derive(Default)]
pub struct Outbox {}
impl Outbox {
    pub fn commit(&mut self, _calls: Vec<(u64, String)>) -> bool {
        todo!()
    }
    pub fn take(&mut self) -> Option<(u64, String)> {
        todo!()
    }
    pub fn ack(&mut self, _id: u64, _result: String) -> bool {
        todo!()
    }
    pub fn result(&self, _id: u64) -> Option<&str> {
        todo!()
    }
    pub fn restart(&mut self) {
        todo!()
    }
}
