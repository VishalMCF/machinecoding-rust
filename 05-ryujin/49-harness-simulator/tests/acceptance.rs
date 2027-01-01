use harness_simulator::*;

#[test]
fn timeout() {
    use Event::*;
    let a = Job {
        attempts: vec![(3, true), (1, true)],
        timeout: 3,
        cancel: None,
    };
    let b = Job {
        attempts: vec![(1, true)],
        timeout: 2,
        cancel: None,
    };
    assert_eq!(
        simulate(&[a, b], 1),
        [
            (0, Start(0, 1)),
            (3, Retry(0)),
            (3, Start(1, 1)),
            (4, Success(1)),
            (4, Start(0, 2)),
            (5, Success(0))
        ]
    );
}

#[test]
fn tie() {
    use Event::*;
    let a = Job {
        attempts: vec![(2, true)],
        timeout: 5,
        cancel: Some(2),
    };
    let mut b = a.clone();
    b.cancel = Some(0);
    assert_eq!(
        simulate(&[a, b], 2),
        [(0, Cancel(1)), (0, Start(0, 1)), (2, Cancel(0))]
    );
}

#[test]
fn parallel() {
    use Event::*;
    let a = Job {
        attempts: vec![(4, false)],
        timeout: 9,
        cancel: None,
    };
    assert_eq!(
        simulate(&[a.clone(), a.clone(), a], 2),
        [
            (0, Start(0, 1)),
            (0, Start(1, 1)),
            (4, Failed(0)),
            (4, Failed(1)),
            (4, Start(2, 1)),
            (8, Failed(2))
        ]
    );
}

#[test]
fn stale() {
    use Event::*;
    let a = Job {
        attempts: vec![(7, true), (4, true)],
        timeout: 5,
        cancel: None,
    };
    assert_eq!(
        simulate(&[a], 1),
        [
            (0, Start(0, 1)),
            (5, Retry(0)),
            (5, Start(0, 2)),
            (9, Success(0))
        ]
    );
}
