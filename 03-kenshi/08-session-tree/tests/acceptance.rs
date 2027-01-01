use session_tree::*;

#[test]
fn fork() {
    let mut s = Session::default();
    s.append(1, "ask".into());
    s.append(9, "first".into());
    s.select(Some(1));
    s.append(2, "second".into());
    assert_eq!(s.path(), ["ask", "second"]);
    s.select(Some(1));
    assert_eq!(s.children(), [9, 2]);
}

#[test]
fn rollback() {
    let mut s = Session::default();
    assert!(s.append(0, "a".into()));
    assert!(!s.select(Some(10)));
    assert!(!s.append(0, "b".into()));
    assert_eq!(s.path(), ["a"]);
}

#[test]
fn root() {
    let mut s = Session::default();
    s.append(1, "a".into());
    assert!(s.select(None));
    assert!(s.path().is_empty());
    assert_eq!(s.children(), [1]);
}
