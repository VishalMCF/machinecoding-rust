use dependency_runner::*;

#[test]
fn diamond() {
    use Action::*;
    let (mut r, a) = Runner::new(vec![vec![], vec![0], vec![0], vec![1, 2]], 2).unwrap();
    assert_eq!(a, [Start(0)]);
    assert_eq!(r.finish(0, true), [Start(1), Start(2)]);
    assert_eq!(r.finish(2, false), [Skip(3)]);
    assert_eq!(r.finish(1, false), [Done]);
    assert!(r.finish(1, true).is_empty());
}

#[test]
fn validate() {
    assert!(matches!(
        Runner::new(vec![vec![0], vec![3]], 1),
        Err(Fault::Invalid)
    ));
    assert!(matches!(
        Runner::new(vec![vec![], vec![2], vec![1]], 3),
        Err(Fault::Cycle)
    ));
}

#[test]
fn ready() {
    use Action::*;
    let (mut r, a) = Runner::new(vec![vec![1, 1], vec![], vec![]], 1).unwrap();
    assert_eq!(a, [Start(1)]);
    assert_eq!(r.finish(1, true), [Start(0)]);
    assert_eq!(r.finish(0, true), [Start(2)]);
}

#[test]
fn cascade() {
    use Action::*;
    let (mut r, _) = Runner::new(vec![vec![], vec![2], vec![0], vec![]], 1).unwrap();
    assert_eq!(r.finish(0, false), [Skip(1), Skip(2), Start(3)]);
    assert_eq!(Runner::new(vec![], 2).unwrap().1, [Done]);
}
