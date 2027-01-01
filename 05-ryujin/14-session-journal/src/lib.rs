//! Recover committed key-value updates from a log interrupted at any byte.

use std::collections::BTreeMap;
#[derive(Debug, PartialEq)]
pub struct Recovery {
    pub state: BTreeMap<String, Vec<u8>>,
    pub offset: usize,
}
pub fn recover(_log: &[u8]) -> Result<Recovery, usize> {
    todo!()
}
