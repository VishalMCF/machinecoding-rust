use reset_window::*;

#[test]
fn restart() {
    use Entry::*;
    assert_eq!(visible(&[User, Reset, System, Note, Assistant]), [2, 4]);
}

#[test]
fn tail() {
    use Entry::*;
    assert!(visible(&[User, Reset, User, Reset]).is_empty());
}

#[test]
fn ordinary() {
    use Entry::*;
    assert_eq!(visible(&[Note, System, User]), [1, 2]);
}
