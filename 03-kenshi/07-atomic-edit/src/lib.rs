//! Apply a batch of replacements against one immutable file snapshot.

#[derive(Debug, PartialEq)]
pub enum Fault {
    Empty(usize),
    Missing(usize),
    Repeated(usize),
    Overlap,
}
pub fn edit(_source: &str, _changes: &[(&str, &str)]) -> Result<String, Fault> {
    todo!()
}
