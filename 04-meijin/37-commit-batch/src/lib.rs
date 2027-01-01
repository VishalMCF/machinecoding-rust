//! Commit transcript entries and document changes together under optimistic revision checks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Append(String),
    Put(String, String),
    Check(String, Option<String>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Stale,
    Failed(usize),
}
#[derive(Default)]
pub struct Store {}
impl Store {
    pub fn apply(&mut self, _expected: u64, _ops: Vec<Op>) -> Result<u64, Fault> {
        todo!()
    }
    pub fn view(&self) -> (u64, &[String]) {
        todo!()
    }
    pub fn get(&self, _key: &str) -> Option<&str> {
        todo!()
    }
}
