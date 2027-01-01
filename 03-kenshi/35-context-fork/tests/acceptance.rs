use context_fork::*;

#[test]
fn branch() {
    let mut h = History::default();
    h.append(0, "a".into());
    h.append(0, "b".into());
    assert!(h.fork(0, 1, 1));
    h.append(1, "c".into());
    assert_eq!(h.read(0), Some(vec!["a", "b"]));
    assert_eq!(h.read(1), Some(vec!["a", "c"]));
}

#[test]
fn invalid() {
    let mut h = History::default();
    assert!(!h.fork(0, 1, 1));
    assert_eq!(h.read(1), None);
    assert!(!h.append(1, "x".into()));
    assert!(!h.fork(0, 0, 0));
}

#[test]
fn nested() {
    let mut h = History::default();
    assert!(h.fork(0, 0, 1));
    h.append(1, "z".into());
    assert!(h.fork(1, 1, 2));
    assert_eq!(h.read(2), Some(vec!["z"]));
}
