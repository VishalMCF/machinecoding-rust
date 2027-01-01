//! Decide how a conversation should handle a new user message.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Policy {
    Steer,
    Follow,
    Reject,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Start,
    Steer,
    Queue,
    Empty,
    Idle,
    Busy,
}
pub fn admit(_text: &str, _busy: bool, _busy_only: bool, _policy: Policy) -> Decision {
    todo!()
}
