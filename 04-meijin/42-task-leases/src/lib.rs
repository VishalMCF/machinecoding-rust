//! Prevent stale workers from publishing results after a reassignment.

#[derive(Default)]
pub struct Leases {}
impl Leases {
    pub fn submit(&mut self, _id: u64) -> bool {
        todo!()
    }
    pub fn claim(&mut self, _duration: u64) -> Option<(u64, u64)> {
        todo!()
    }
    pub fn advance(&mut self, _now: u64) -> Vec<u64> {
        todo!()
    }
    pub fn renew(&mut self, _id: u64, _token: u64, _duration: u64) -> bool {
        todo!()
    }
    pub fn finish(&mut self, _id: u64, _token: u64) -> bool {
        todo!()
    }
}
