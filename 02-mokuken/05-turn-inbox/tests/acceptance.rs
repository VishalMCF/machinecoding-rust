use turn_inbox::*;

#[test]
fn priority() {
    let mut q = Inbox::default();
    q.push(Lane::FollowUp, "later".into());
    q.push(Lane::Steering, "stop".into());
    assert_eq!(q.poll(true, true), ["stop"]);
    assert_eq!(q.poll(true, false), ["later"]);
}

#[test]
fn fifo() {
    let mut q = Inbox::default();
    for x in ["a", "b", "c"] {
        q.push(Lane::Steering, x.into());
    }
    assert_eq!(q.poll(false, false), ["a"]);
    assert_eq!(q.poll(false, true), ["b", "c"]);
}

#[test]
fn busy() {
    let mut q = Inbox::default();
    q.push(Lane::FollowUp, "x".into());
    assert!(q.poll(false, true).is_empty());
    q.clear(Lane::FollowUp);
    assert!(q.poll(true, true).is_empty());
}
