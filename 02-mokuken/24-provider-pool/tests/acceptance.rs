use provider_pool::*;

#[test]
fn reuse() {
    let mut p = Pool::default();
    assert_eq!(p.bind(1, "x", "a"), 1);
    assert_eq!(p.bind(1, "x", "a"), 1);
    assert_eq!(p.bind(1, "x", "b"), 2);
}

#[test]
fn isolate() {
    let mut p = Pool::default();
    p.bind(2, "x", "a");
    assert_eq!(p.bind(3, "x", "a"), 2);
    assert_eq!(p.release(2), Some(1));
    assert_eq!(p.release(2), None);
}

#[test]
fn replace() {
    let mut p = Pool::default();
    p.bind(0, "x", "a");
    p.bind(0, "y", "a");
    p.release(0);
    assert_eq!(p.bind(0, "x", "a"), 3);
}
