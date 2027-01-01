//! Install a summary only if the transcript prefix it represents is still valid.

#[derive(Default)]
pub struct Context {}
impl Context {
    pub fn append(&mut self, _text: String) {
        todo!()
    }
    pub fn begin(&mut self, _count: usize) -> Option<(u64, Vec<String>)> {
        todo!()
    }
    pub fn finish(&mut self, _ticket: u64, _summary: String) -> bool {
        todo!()
    }
    pub fn reset(&mut self) {
        todo!()
    }
    pub fn view(&self) -> &[String] {
        todo!()
    }
}
