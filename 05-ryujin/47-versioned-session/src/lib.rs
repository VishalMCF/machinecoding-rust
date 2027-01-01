//! Let concurrent agent tasks edit shared conversation documents with optimistic conflict detection.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    Unknown,
    Conflict,
}
#[derive(Default)]
pub struct Database {}
impl Database {
    pub fn begin(&mut self) -> u64 {
        todo!()
    }
    pub fn get(&mut self, _tx: u64, _key: &str) -> Result<Option<String>, Fault> {
        todo!()
    }
    pub fn put(&mut self, _tx: u64, _key: &str, _value: Option<String>) -> bool {
        todo!()
    }
    pub fn commit(&mut self, _tx: u64) -> Result<u64, Fault> {
        todo!()
    }
    pub fn abort(&mut self, _tx: u64) -> bool {
        todo!()
    }
    pub fn vacuum(&mut self) -> usize {
        todo!()
    }
}
