use retry_clock::*;

#[test]
fn deadline() {
    let mut c = Clock::new(1, 5, 10);
    assert_eq!(
        c.step(2, Event::Result(1, Reply::Busy(12))),
        Some(Action::Wait(14))
    );
    assert_eq!(c.step(13, Event::Tick), None);
    assert_eq!(c.step(14, Event::Tick), Some(Action::Start(2)));
    assert_eq!(
        c.step(14, Event::Result(2, Reply::Busy(0))),
        Some(Action::Failed)
    );
}

#[test]
fn stale() {
    let mut c = Clock::new(3, 4, 6);
    c.step(0, Event::Result(1, Reply::Busy(0)));
    c.step(4, Event::Tick);
    assert_eq!(c.step(4, Event::Result(1, Reply::Ok)), None);
    assert_eq!(
        c.step(4, Event::Result(2, Reply::Busy(0))),
        Some(Action::Wait(10))
    );
}

#[test]
fn abort() {
    let mut c = Clock::new(2, 10, 10);
    assert_eq!(
        c.step(u64::MAX, Event::Result(1, Reply::Busy(0))),
        Some(Action::Wait(u64::MAX))
    );
    assert_eq!(c.step(u64::MAX, Event::Cancel), Some(Action::Cancelled));
    assert_eq!(c.step(u64::MAX, Event::Tick), None);
}
