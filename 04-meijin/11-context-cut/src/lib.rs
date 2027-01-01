//! Fit a conversation into a model window while keeping complete recent turns.

pub struct Turn<'a> {
    pub costs: &'a [u64],
    pub open: bool,
}
#[derive(Debug, PartialEq)]
pub enum Plan {
    Keep,
    Cut(usize),
    Blocked,
}
pub fn plan(_turns: &[Turn<'_>], _window: u64, _pinned: u64, _reserve: u64, _summary: u64) -> Plan {
    todo!()
}
