use input_gate::*;

#[test]
fn interrupt() {
    assert_eq!(admit("stop", true, true, Policy::Steer), Decision::Steer);
}

#[test]
fn empty_first() {
    assert_eq!(admit(" \n", false, true, Policy::Reject), Decision::Empty);
}

#[test]
fn idle() {
    assert_eq!(admit("hi", false, true, Policy::Follow), Decision::Idle);
    assert_eq!(admit("hi", false, false, Policy::Reject), Decision::Start);
}

#[test]
fn busy() {
    assert_eq!(admit("hi", true, false, Policy::Follow), Decision::Queue);
    assert_eq!(admit("hi", true, false, Policy::Reject), Decision::Busy);
}
