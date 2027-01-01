//! Choose the messages visible to the next model call after a reset.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Reset,
    Note,
    System,
    User,
    Assistant,
}
pub fn visible(_entries: &[Entry]) -> Vec<usize> {
    todo!()
}
