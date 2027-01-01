//! Branch a transcript at a historical entry and let each branch grow independently.

pub struct History {}
impl History {
    pub fn append(&mut self, _id: u64, _text: String) -> bool {
        todo!()
    }
    pub fn fork(&mut self, _from: u64, _count: usize, _to: u64) -> bool {
        todo!()
    }
    pub fn read(&self, _id: u64) -> Option<Vec<&str>> {
        todo!()
    }
}
impl Default for History {
    fn default() -> Self {
        todo!()
    }
}
