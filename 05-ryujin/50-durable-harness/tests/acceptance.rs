use durable_harness::*;

#[test]
fn partial_recovery() {
    use Action::*;
    let mut h = Harness::new(2);
    assert_eq!(h.submit(7, "go".into()), [Model(7, 1)]);
    let names = vec!["a".into(), "b".into()];
    assert_eq!(
        h.model(7, 1, Reply::Calls(names.clone())),
        [Tool(7, 1, 0, "a".into()), Tool(7, 1, 1, "b".into())]
    );
    assert!(h.tool(7, 1, 1, "B".into()).is_empty());
    let (mut h, actions) = Harness::restore(h.checkpoint());
    assert_eq!(actions, [Tool(7, 1, 0, "a".into())]);
    assert_eq!(h.tool(7, 1, 0, "A".into()), [Model(7, 2)]);
    assert_eq!(
        h.log(),
        [
            Entry::User(7, "go".into()),
            Entry::Calls(7, 1, names),
            Entry::Result(7, 1, 0, "A".into()),
            Entry::Result(7, 1, 1, "B".into())
        ]
    );
}

#[test]
fn cancel_queue() {
    let mut h = Harness::new(3);
    h.submit(1, "a".into());
    h.submit(2, "b".into());
    h.submit(3, "c".into());
    assert!(h.cancel(2).is_empty());
    assert_eq!(h.cancel(1), [Action::Model(3, 1)]);
    assert!(h.submit(2, "again".into()).is_empty());
    assert!(h.model(1, 1, Reply::Answer("late".into())).is_empty());
    assert_eq!(
        h.log(),
        [
            Entry::User(1, "a".into()),
            Entry::Cancelled(1),
            Entry::User(3, "c".into())
        ]
    );
}

#[test]
fn limit() {
    let mut h = Harness::new(1);
    h.submit(1, "go".into());
    h.submit(2, "next".into());
    h.model(1, 1, Reply::Calls(vec!["x".into()]));
    assert_eq!(h.tool(1, 1, 0, "x".into()), [Action::Model(2, 1)]);
    assert_eq!(h.log()[3], Entry::Limited(1));
    assert!(h.tool(1, 1, 0, "late".into()).is_empty());
}

#[test]
fn snapshot() {
    let mut h = Harness::new(1);
    h.submit(9, "test".into());
    let saved = h.checkpoint();
    h.cancel(9);
    let (mut r, a) = Harness::restore(saved);
    assert_eq!(a, [Action::Model(9, 1)]);
    r.model(9, 1, Reply::Answer("yes".into()));
    let (mut r, a) = Harness::restore(r.checkpoint());
    assert!(a.is_empty());
    assert!(r.submit(9, "same".into()).is_empty());
    assert_eq!(
        r.log(),
        [
            Entry::User(9, "test".into()),
            Entry::Answer(9, "yes".into())
        ]
    );
}
