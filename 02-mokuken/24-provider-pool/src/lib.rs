//! Reuse provider connections until the conversation switches models.

#[derive(Default)]
pub struct Pool {}
impl Pool {
    pub fn bind(&mut self, _conversation: u64, _provider: &str, _model: &str) -> u64 {
        todo!()
    }
    pub fn release(&mut self, _conversation: u64) -> Option<u64> {
        todo!()
    }
}
