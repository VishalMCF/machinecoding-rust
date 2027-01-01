use checkpoint_replay::*;

#[test]
fn crash() {
    use Event::*;
    let mut log = vec![Begin(1), Delta(1, "partial".into())];
    assert_eq!(recover(&log, 2), Ok(Plan::Repair(Fail(1), Some(2))));
    log.push(Fail(1));
    assert_eq!(recover(&log, 2), Ok(Plan::Start(2)));
    log.extend([Begin(2), Delta(2, "ok".into()), Commit(2)]);
    assert_eq!(recover(&log, 2), Ok(Plan::Answer("ok".into())));
}

#[test]
fn exhaust() {
    use Event::*;
    assert_eq!(recover(&[Begin(1)], 1), Ok(Plan::Repair(Fail(1), None)));
    assert_eq!(recover(&[Begin(1), Fail(1)], 1), Ok(Plan::Exhausted));
    assert_eq!(recover(&[Begin(1), Fail(1), Begin(2)], 1), Err(2));
}

#[test]
fn corrupt() {
    use Event::*;
    assert_eq!(recover(&[Begin(1), Commit(1), Fail(1)], 3), Err(2));
    assert_eq!(recover(&[Begin(1), Delta(2, "x".into())], 2), Err(1));
    assert_eq!(recover(&[Begin(1), Begin(2)], 2), Err(1));
}

#[test]
fn empty() {
    assert_eq!(recover(&[], 1), Ok(Plan::Start(1)));
}
