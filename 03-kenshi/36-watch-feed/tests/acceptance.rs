use watch_feed::*;

#[test]
fn gap() {
    let mut w = Watch::new(1);
    w.commit(vec!["a".into()]);
    assert_eq!(w.commit(vec!["b".into(), "c".into()]), 2);
    assert_eq!(w.since(0), Feed::Reset(2));
    assert_eq!(
        w.since(1),
        Feed::Changes(vec![(2, vec!["b".into(), "c".into()])])
    );
}

#[test]
fn future() {
    let w = Watch::new(2);
    assert_eq!(w.since(1), Feed::Reset(0));
    assert_eq!(w.since(0), Feed::Changes(vec![]));
}

#[test]
fn repeat() {
    let mut w = Watch::new(2);
    w.commit(vec!["x".into()]);
    assert_eq!(w.since(0), w.since(0));
    assert_eq!(w.since(1), Feed::Changes(vec![]));
}
