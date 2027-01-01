//! Resume a parent when enough child tasks return successfully.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Won(Vec<String>, Vec<u64>),
    Lost(Vec<u64>),
}
pub struct Join {}
impl Join {
    pub fn new(_children: Vec<u64>, _required: usize) -> Self {
        todo!()
    }
    pub fn finish(&mut self, _id: u64, _value: Option<String>) -> Option<Outcome> {
        todo!()
    }
    pub fn abort(&mut self) -> Option<Outcome> {
        todo!()
    }
}
