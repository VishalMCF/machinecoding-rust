//! Choose the next action after a provider returns a response.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    Stop,
    Fail,
    Discard,
    Answer,
    Limit,
    Dispatch(usize),
}
pub fn decide(
    _cancelled: bool,
    _failed: bool,
    _truncated: bool,
    _calls: usize,
    _remaining: usize,
) -> Next {
    todo!()
}
