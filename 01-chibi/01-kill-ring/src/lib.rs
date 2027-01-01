//! Let an editor recover deleted text and cycle through earlier deletions.

pub enum Mode {
    New,
    Append,
    Prepend,
}
#[derive(Default)]
pub struct Ring {}
impl Ring {
    pub fn push(&mut self, _text: &str, _mode: Mode) {
        todo!()
    }
    pub fn peek(&self) -> Option<&str> {
        todo!()
    }
    pub fn rotate(&mut self) {
        todo!()
    }
}
