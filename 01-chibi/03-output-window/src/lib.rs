//! Show as many complete output lines as a byte budget permits.

pub enum Side {
    Head,
    Tail,
}
pub fn window(
    _lines: &[&str],
    _side: Side,
    _max_lines: usize,
    _max_bytes: usize,
) -> (String, usize) {
    todo!()
}
