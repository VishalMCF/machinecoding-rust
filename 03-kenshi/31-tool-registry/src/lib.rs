//! Replace a live extension registry without changing tools already captured by a turn.

#[derive(Default)]
pub struct Registry {}
impl Registry {
    pub fn reload(&mut self, _items: &[(&str, &str)]) -> Result<u64, usize> {
        todo!()
    }
    pub fn snapshot(&self) -> Snapshot {
        todo!()
    }
}
pub struct Snapshot {}
impl Snapshot {
    pub fn lookup(&self, _key: &str) -> Option<&str> {
        todo!()
    }
    pub fn version(&self) -> u64 {
        todo!()
    }
}
