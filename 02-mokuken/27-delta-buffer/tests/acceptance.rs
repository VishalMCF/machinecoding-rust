use delta_buffer::*;

#[test]
fn across() {
    let mut b = Buffer::new(3);
    assert!(b.push("a").is_empty());
    assert_eq!(b.push("bcdefg"), ["abc", "def"]);
    assert_eq!(b.flush(), Some("g".into()));
}

#[test]
fn unicode() {
    let mut b = Buffer::new(2);
    assert_eq!(b.push("aπ🙂"), ["a", "π", "🙂"]);
    assert_eq!(b.flush(), None);
}

#[test]
fn reuse() {
    let mut b = Buffer::new(4);
    b.push("hi");
    assert!(b.flush().is_some());
    assert_eq!(b.flush(), None);
    assert_eq!(b.push("rust"), ["rust"]);
}
