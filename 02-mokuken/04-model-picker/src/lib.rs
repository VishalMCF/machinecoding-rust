//! Resolve a shorthand model request against an ordered provider catalog.

#[derive(Debug, PartialEq)]
pub enum Pick {
    Missing,
    One(usize),
    Ambiguous(Vec<usize>),
}
pub fn pick(
    _catalog: &[(&str, &str)],
    _query: &str,
    _preferred: Option<&str>,
    _disabled: &[&str],
) -> Pick {
    todo!()
}
