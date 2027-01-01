//! Switch between conversation branches without copying prior messages.

#[derive(Default)]
pub struct Session {}
impl Session {
    pub fn append(&mut self, _id: u64, _text: String) -> bool {
        todo!()
    }
    pub fn select(&mut self, _id: Option<u64>) -> bool {
        todo!()
    }
    pub fn path(&self) -> Vec<&str> {
        todo!()
    }
    pub fn children(&self) -> Vec<u64> {
        todo!()
    }
}
