//! Build a restartable single-conversation runtime that coordinates user input, model turns, parallel tools and cancellation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Answer(String),
    Calls(Vec<String>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Model(u64, u32),
    Tool(u64, u32, usize, String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    User(u64, String),
    Answer(u64, String),
    Calls(u64, u32, Vec<String>),
    Result(u64, u32, usize, String),
    Limited(u64),
    Cancelled(u64),
}
pub struct Harness {}
impl Harness {
    pub fn new(_limit: u32) -> Self {
        todo!()
    }
    pub fn submit(&mut self, _id: u64, _text: String) -> Vec<Action> {
        todo!()
    }
    pub fn model(&mut self, _id: u64, _turn: u32, _reply: Reply) -> Vec<Action> {
        todo!()
    }
    pub fn tool(&mut self, _id: u64, _turn: u32, _index: usize, _text: String) -> Vec<Action> {
        todo!()
    }
    pub fn cancel(&mut self, _id: u64) -> Vec<Action> {
        todo!()
    }
    pub fn checkpoint(&self) -> Checkpoint {
        todo!()
    }
    pub fn restore(_saved: Checkpoint) -> (Self, Vec<Action>) {
        todo!()
    }
    pub fn log(&self) -> &[Entry] {
        todo!()
    }
}
pub struct Checkpoint {}
