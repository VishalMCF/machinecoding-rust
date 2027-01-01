use tool_batch::*;

#[test]
fn out_of_order() {
    use Action::*;
    use Mode::*;
    let (mut b, actions) = Batch::new(vec![Parallel, Parallel, Parallel], 2);
    assert_eq!(actions, [Start(0), Start(1)]);
    assert_eq!(b.finish(1, "b".into(), false), [Start(2)]);
    assert_eq!(
        b.finish(0, "a".into(), false),
        [Publish(0, Some("a".into())), Publish(1, Some("b".into()))]
    );
}

#[test]
fn barrier() {
    use Action::*;
    use Mode::*;
    let (mut b, a) = Batch::new(vec![Parallel, Serial, Parallel], 3);
    assert_eq!(a, [Start(0)]);
    assert!(b.finish(2, "".into(), true).is_empty());
    assert_eq!(
        b.finish(0, "".into(), false),
        [Publish(0, Some("".into())), Start(1)]
    );
    assert_eq!(
        b.finish(1, "".into(), false),
        [Publish(1, Some("".into())), Start(2)]
    );
}

#[test]
fn halt() {
    use Action::*;
    use Mode::*;
    let (mut b, _) = Batch::new(vec![Parallel, Parallel, Parallel, Serial], 3);
    b.finish(2, "c".into(), false);
    assert_eq!(
        b.finish(1, "b".into(), true),
        [
            Cancel(0),
            Publish(0, None),
            Publish(1, Some("b".into())),
            Publish(2, Some("c".into())),
            Publish(3, None),
            Done
        ]
    );
    assert!(b.finish(0, "".into(), false).is_empty());
}

#[test]
fn empty() {
    assert_eq!(Batch::new(vec![], 1).1, [Action::Done]);
}
