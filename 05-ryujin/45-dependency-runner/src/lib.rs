//! Execute a graph of dependent tool calls with bounded parallelism and deterministic failure propagation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Invalid,
    Cycle,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Start(usize),
    Skip(usize),
    Done,
}
pub struct Runner {}
impl Runner {
    pub fn new(_deps: Vec<Vec<usize>>, _width: usize) -> Result<(Self, Vec<Action>), Fault> {
        todo!()
    }
    pub fn finish(&mut self, _id: usize, _ok: bool) -> Vec<Action> {
        todo!()
    }
}
