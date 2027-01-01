//! Run extension hooks in order before committing a user message.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Keep,
    Replace(String),
    Reject(String),
}
pub fn apply(_text: &str, _hooks: &[fn(&str) -> Change]) -> Result<String, (usize, String)> {
    todo!()
}
