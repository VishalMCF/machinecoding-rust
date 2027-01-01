//! Drive one provider request through retries using a virtual clock.

pub enum Reply {
    Ok,
    Fatal,
    Busy(u64),
}
pub enum Event {
    Tick,
    Cancel,
    Result(u64, Reply),
}
#[derive(Debug, PartialEq)]
pub enum Action {
    Start(u64),
    Wait(u64),
    Succeeded,
    Failed,
    Cancelled,
}
pub struct Clock {}
impl Clock {
    pub fn new(_limit: u32, _base: u64, _cap: u64) -> Self {
        todo!()
    }
    pub fn step(&mut self, _now: u64, _event: Event) -> Option<Action> {
        todo!()
    }
}
