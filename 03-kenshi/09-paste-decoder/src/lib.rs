//! Recognize terminal paste frames even when their delimiters cross input chunks.

#[derive(Debug, PartialEq)]
pub enum Event {
    Key(char),
    Paste(String),
    Incomplete(String),
}
#[derive(Default)]
pub struct Decoder {}
impl Decoder {
    pub fn feed(&mut self, _chunk: &str) -> Vec<Event> {
        todo!()
    }
    pub fn finish(&mut self) -> Vec<Event> {
        todo!()
    }
}
