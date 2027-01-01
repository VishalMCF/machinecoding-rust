use task_leases::*;

#[test]
fn stale() {
    let mut l = Leases::default();
    l.submit(7);
    assert_eq!(l.claim(2), Some((7, 1)));
    assert_eq!(l.advance(2), [7]);
    assert_eq!(l.claim(5), Some((7, 2)));
    assert!(!l.finish(7, 1));
    assert!(l.finish(7, 2));
    assert!(!l.submit(7));
}

#[test]
fn renew() {
    let mut l = Leases::default();
    l.submit(3);
    l.claim(2);
    l.advance(1);
    assert!(l.renew(3, 1, 5));
    assert!(l.advance(2).is_empty());
    assert_eq!(l.advance(6), [3]);
}

#[test]
fn order() {
    let mut l = Leases::default();
    for id in [8, 1, 3] {
        l.submit(id);
    }
    l.claim(2);
    l.claim(2);
    assert_eq!(l.advance(3), [8, 1]);
    assert_eq!(l.claim(1), Some((3, 3)));
}
