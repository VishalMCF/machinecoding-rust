use kill_ring::*;

#[test]
fn backward_delete() {
    let mut r = Ring::default();
    r.push("world", Mode::New);
    r.push("hello ", Mode::Prepend);
    assert_eq!(r.peek(), Some("hello world"));
}

#[test]
fn cycle() {
    let mut r = Ring::default();
    r.push("x", Mode::Append);
    r.push("y", Mode::New);
    r.push("z", Mode::Append);
    r.rotate();
    assert_eq!(r.peek(), Some("x"));
    r.rotate();
    assert_eq!(r.peek(), Some("yz"));
}

#[test]
fn empty() {
    let mut r = Ring::default();
    r.rotate();
    r.push("", Mode::New);
    assert_eq!(r.peek(), None);
}
