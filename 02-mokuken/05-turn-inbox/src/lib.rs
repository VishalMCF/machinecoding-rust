//! Deliver steering messages before queued follow-ups at safe turn boundaries.

pub enum Lane {
    Steering,
    FollowUp,
}
#[derive(Default)]
pub struct Inbox {}
impl Inbox {
    pub fn push(&mut self, _lane: Lane, _msg: String) {
        todo!()
    }
    pub fn poll(&mut self, _idle: bool, _all: bool) -> Vec<String> {
        todo!()
    }
    pub fn clear(&mut self, _lane: Lane) {
        todo!()
    }
}
