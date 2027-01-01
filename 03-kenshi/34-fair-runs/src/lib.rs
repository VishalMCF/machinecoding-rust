//! Share a worker pool across active conversations without running two jobs from one conversation at once.

#[derive(Default)]
pub struct Dispatcher {}
impl Dispatcher {
    pub fn submit(&mut self, _conversation: u64, _job: u64) {
        todo!()
    }
    pub fn take(&mut self) -> Option<(u64, u64)> {
        todo!()
    }
    pub fn finish(&mut self, _job: u64) -> bool {
        todo!()
    }
}
