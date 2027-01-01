//! Batch streamed text into updates before committing it to a conversation.

pub struct Buffer {}
impl Buffer {
    pub fn new(_target: usize) -> Self {
        todo!()
    }
    pub fn push(&mut self, _delta: &str) -> Vec<String> {
        todo!()
    }
    pub fn flush(&mut self) -> Option<String> {
        todo!()
    }
}
