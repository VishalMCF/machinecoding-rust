use tool_outbox::*;

#[test]
fn replay() {
    let mut o = Outbox::default();
    o.commit(vec![(9, "a".into()), (2, "b".into())]);
    o.take();
    o.restart();
    assert_eq!(o.take(), Some((9, "a".into())));
    assert!(o.ack(9, "ok".into()));
    o.restart();
    assert_eq!(o.take(), Some((2, "b".into())));
    assert_eq!(o.result(9), Some("ok"));
}

#[test]
fn late() {
    let mut o = Outbox::default();
    o.commit(vec![(3, "a".into())]);
    assert!(!o.ack(3, "x".into()));
    o.take();
    o.restart();
    assert!(o.ack(3, "ok".into()));
    assert!(!o.ack(3, "late".into()));
    assert_eq!(o.take(), None);
}

#[test]
fn atomic() {
    let mut o = Outbox::default();
    assert!(!o.commit(vec![(0, "a".into()), (0, "b".into())]));
    assert_eq!(o.take(), None);
    assert!(o.commit(vec![(0, "a".into())]));
    assert!(!o.commit(vec![(1, "x".into()), (0, "b".into())]));
    o.take();
    assert_eq!(o.take(), None);
}
