//! Coordinate parallel tools and exclusive calls while publishing results in request order.

pub enum Mode {
    Parallel,
    Serial,
}
#[derive(Debug, PartialEq)]
pub enum Action {
    Start(usize),
    Cancel(usize),
    Publish(usize, Option<String>),
    Done,
}
pub struct Batch {}
impl Batch {
    pub fn new(_modes: Vec<Mode>, _width: usize) -> (Self, Vec<Action>) {
        todo!()
    }
    pub fn finish(&mut self, _id: usize, _value: String, _halt: bool) -> Vec<Action> {
        todo!()
    }
}
