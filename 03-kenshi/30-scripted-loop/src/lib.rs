//! Run an agent against a deterministic sequence of model replies and local tool functions.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Answer(String),
    Call(String, String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    User(String),
    Call(String, String),
    Result(String),
    Answer(String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Answered,
    Limit,
    Exhausted,
}
pub fn run(
    _user: &str,
    _script: &[Reply],
    _tools: &[(&str, fn(&str) -> String)],
    _limit: usize,
) -> (Vec<Entry>, End) {
    todo!()
}
