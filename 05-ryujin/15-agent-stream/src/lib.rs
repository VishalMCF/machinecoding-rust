//! Build a thread-safe event stream with backpressure, a final result and cancellation.

pub struct Producer {}
pub struct Consumer {}
#[derive(Debug, PartialEq)]
pub enum Read {
    Item(String),
    End(Option<String>),
}
pub fn channel(_capacity: usize) -> (Producer, Consumer) {
    todo!()
}
impl Clone for Producer {
    fn clone(&self) -> Self {
        todo!()
    }
}
impl Producer {
    pub fn send(&self, _value: String) -> Result<(), String> {
        todo!()
    }
    pub fn close(&self, _result: String) -> bool {
        todo!()
    }
}
impl Consumer {
    pub fn recv(&mut self) -> Read {
        todo!()
    }
}
