use tool_registry::*;

#[test]
fn frozen() {
    let mut r = Registry::default();
    assert_eq!(r.reload(&[("read", "v1")]), Ok(1));
    let s = r.snapshot();
    r.reload(&[("read", "v2")]).unwrap();
    assert_eq!(s.lookup("read"), Some("v1"));
    assert_eq!(r.snapshot().version(), 2);
}

#[test]
fn rollback() {
    let mut r = Registry::default();
    r.reload(&[("a", "x")]).unwrap();
    assert_eq!(r.reload(&[("b", "y"), ("b", "z")]), Err(1));
    assert_eq!(r.snapshot().version(), 1);
    assert_eq!(r.snapshot().lookup("a"), Some("x"));
}

#[test]
fn invalid() {
    let mut r = Registry::default();
    assert_eq!(r.reload(&[("a", " ")]), Err(0));
    let s = r.snapshot();
    drop(r);
    assert_eq!(s.version(), 0);
    assert_eq!(s.lookup("a"), None);
}
