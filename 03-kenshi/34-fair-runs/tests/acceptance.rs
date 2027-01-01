use fair_runs::*;

#[test]
fn rotation() {
    let mut d = Dispatcher::default();
    d.submit(1, 4);
    d.submit(1, 5);
    d.submit(2, 6);
    assert_eq!(d.take(), Some((1, 4)));
    assert!(d.finish(4));
    assert_eq!(d.take(), Some((2, 6)));
    assert_eq!(d.take(), Some((1, 5)));
}

#[test]
fn busy() {
    let mut d = Dispatcher::default();
    d.submit(1, 1);
    d.take();
    d.submit(1, 2);
    assert_eq!(d.take(), None);
    assert!(!d.finish(2));
    assert!(d.finish(1));
    assert_eq!(d.take(), Some((1, 2)));
}

#[test]
fn duplicate() {
    let mut d = Dispatcher::default();
    d.submit(0, 0);
    d.take();
    assert!(d.finish(0));
    assert!(!d.finish(0));
    assert_eq!(d.take(), None);
}
