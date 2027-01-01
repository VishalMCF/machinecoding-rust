use turn_stop::*;

#[test]
fn exact() {
    assert_eq!(decide(false, false, false, 2, 2), Next::Dispatch(2));
}

#[test]
fn precedence() {
    assert_eq!(decide(true, true, true, 2, 0), Next::Stop);
    assert_eq!(decide(false, true, true, 2, 0), Next::Fail);
    assert_eq!(decide(false, false, true, 1, 2), Next::Discard);
}

#[test]
fn budget() {
    assert_eq!(decide(false, false, false, 0, 0), Next::Answer);
    assert_eq!(decide(false, false, false, 1, 0), Next::Limit);
}
