//! Serve reconnecting observers from a bounded history of committed conversation changes.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feed {
    Changes(Vec<(u64, Vec<String>)>),
    Reset(u64),
}
pub struct Watch {}
impl Watch {
    pub fn new(_limit: usize) -> Self {
        todo!()
    }
    pub fn commit(&mut self, _changes: Vec<String>) -> u64 {
        todo!()
    }
    pub fn since(&self, _cursor: u64) -> Feed {
        todo!()
    }
}
