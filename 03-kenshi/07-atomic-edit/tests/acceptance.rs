use atomic_edit::*;

#[test]
fn snapshot() {
    assert_eq!(edit("ab", &[("b", "a"), ("a", "ππ")]), Ok("ππa".into()));
}

#[test]
fn self_overlap() {
    assert_eq!(edit("aaa", &[("aa", "x")]), Err(Fault::Repeated(0)));
}

#[test]
fn collision() {
    assert_eq!(edit("abc", &[("ab", ""), ("bc", "")]), Err(Fault::Overlap));
}

#[test]
fn priority() {
    assert_eq!(
        edit("abc", &[("ab", ""), ("bc", ""), ("d", "")]),
        Err(Fault::Missing(2))
    );
    assert_eq!(edit("", &[("", "x")]), Err(Fault::Empty(0)));
}
