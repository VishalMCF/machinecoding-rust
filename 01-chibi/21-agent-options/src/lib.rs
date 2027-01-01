//! Resolve generation settings for a single conversation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub model: Option<String>,
    pub limit: Option<u32>,
    pub stream: Option<bool>,
}
pub fn resolve(_layers: &[Layer]) -> (String, u32, bool) {
    todo!()
}
