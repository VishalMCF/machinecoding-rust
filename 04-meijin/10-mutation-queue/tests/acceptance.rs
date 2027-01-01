use mutation_queue::*;

#[test]
fn blocked_neighbor() {
    let mut s = Scheduler::default();
    assert_eq!(s.submit(1, &["a"]), [1]);
    assert!(s.submit(2, &["a", "b"]).is_empty());
    assert!(s.submit(3, &["b"]).is_empty());
    assert_eq!(s.submit(4, &["c"]), [4]);
    assert_eq!(s.cancel(2), [3]);
}

#[test]
fn fan_out() {
    let mut s = Scheduler::default();
    s.submit(1, &["b", "a", "a"]);
    s.submit(9, &["a"]);
    s.submit(2, &["b"]);
    assert_eq!(s.complete(1), [9, 2]);
}

#[test]
fn join() {
    let mut s = Scheduler::default();
    s.submit(1, &["a"]);
    s.submit(2, &["b"]);
    s.submit(3, &["b", "a"]);
    assert!(s.cancel(1).is_empty());
    assert!(s.complete(3).is_empty());
    assert!(s.complete(1).is_empty());
    assert_eq!(s.complete(2), [3]);
}
