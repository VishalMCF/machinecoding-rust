//! Reassemble out-of-order provider fragments and detect inconsistent retransmissions.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    More(String),
    Done(String),
    Fault,
    Closed,
}
#[derive(Default)]
pub struct Stream {}
impl Stream {
    pub fn push(&mut self, _index: u32, _text: &str, _last: bool) -> Step {
        todo!()
    }
}
