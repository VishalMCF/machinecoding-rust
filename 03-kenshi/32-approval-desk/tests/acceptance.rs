use approval_desk::*;

#[test]
fn expire() {
    let mut d = Desk::default();
    d.park(9, 3);
    d.park(1, 3);
    d.park(8, 2);
    assert_eq!(d.advance(3), [8, 1, 9]);
    assert_eq!(d.resolve(8, true), None);
}

#[test]
fn once() {
    let mut d = Desk::default();
    assert!(d.park(2, 3));
    assert_eq!(d.resolve(2, false), Some(Action::Deny(2)));
    assert!(!d.park(2, 5));
    assert!(d.advance(9).is_empty());
}

#[test]
fn clock() {
    let mut d = Desk::default();
    d.advance(7);
    d.advance(1);
    assert!(!d.park(1, 7));
    assert!(d.park(1, 8));
    assert_eq!(d.resolve(1, true), Some(Action::Resume(1)));
}
