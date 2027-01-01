use spend_guard::*;

#[test]
fn refund() {
    let mut b = Budget::new(10);
    assert!(b.reserve(1, 8));
    assert!(!b.reserve(2, 3));
    assert!(b.settle(1, 5));
    assert!(b.reserve(2, 3));
    assert_eq!(b.available(), 2);
}

#[test]
fn atomic() {
    let mut b = Budget::new(9);
    b.reserve(1, 3);
    assert!(!b.settle(1, 4));
    assert_eq!(b.available(), 6);
    assert!(b.cancel(1));
    assert!(!b.reserve(1, 2));
    assert_eq!(b.available(), 9);
}

#[test]
fn wide() {
    let mut b = Budget::new(u64::MAX);
    assert!(b.reserve(1, u64::MAX));
    assert!(!b.reserve(2, 1));
    assert!(b.reserve(2, 0));
    assert!(!b.cancel(3));
}
