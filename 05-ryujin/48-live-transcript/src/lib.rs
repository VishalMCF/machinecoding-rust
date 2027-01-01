//! Keep a local transcript consistent while historical pages and live revisions arrive independently.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Upsert(u64, String),
    Delete(u64),
    Reset,
}
pub struct Replica {}
impl Replica {
    pub fn new(_revision: u64, _entries: Vec<(u64, String)>) -> Self {
        todo!()
    }
    pub fn live(&mut self, _revision: u64, _change: Change) {
        todo!()
    }
    pub fn page(&mut self, _snapshot: u64, _entries: Vec<(u64, String)>) -> bool {
        todo!()
    }
    pub fn view(&self) -> (u64, Vec<(u64, &str)>) {
        todo!()
    }
}
