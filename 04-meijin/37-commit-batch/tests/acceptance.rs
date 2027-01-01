use commit_batch::*;

#[test]
fn rollback() {
    use Op::*;
    let mut s = Store::default();
    assert_eq!(
        s.apply(
            0,
            vec![
                Append("a".into()),
                Put("k".into(), "v".into()),
                Check("k".into(), None)
            ]
        ),
        Err(Fault::Failed(2))
    );
    assert_eq!(s.view(), (0, &[][..]));
    assert_eq!(s.get("k"), None);
}

#[test]
fn staged() {
    use Op::*;
    let mut s = Store::default();
    assert_eq!(
        s.apply(
            0,
            vec![
                Put("k".into(), "v".into()),
                Check("k".into(), Some("v".into()))
            ]
        ),
        Ok(1)
    );
    assert_eq!(s.get("k"), Some("v"));
}

#[test]
fn stale() {
    let mut s = Store::default();
    assert_eq!(s.apply(0, vec![]), Ok(1));
    assert_eq!(
        s.apply(0, vec![Op::Check("x".into(), Some("".into()))]),
        Err(Fault::Stale)
    );
}
