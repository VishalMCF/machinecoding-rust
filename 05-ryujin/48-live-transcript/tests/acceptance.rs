use live_transcript::*;

#[test]
fn gap() {
    let mut r = Replica::new(4, vec![(9, "z".into())]);
    r.live(6, Change::Delete(2));
    assert!(r.page(4, vec![(2, "old".into())]));
    assert_eq!(r.view(), (4, vec![(2, "old"), (9, "z")]));
    r.live(5, Change::Upsert(9, "new".into()));
    assert_eq!(r.view(), (6, vec![(9, "new")]));
}

#[test]
fn tombstone() {
    let mut r = Replica::new(0, vec![]);
    r.live(1, Change::Delete(2));
    r.live(2, Change::Upsert(1, "new".into()));
    assert!(r.page(0, vec![(1, "old".into()), (2, "x".into())]));
    assert_eq!(r.view(), (2, vec![(1, "new")]));
}

#[test]
fn reset() {
    let mut r = Replica::new(8, vec![(1, "a".into())]);
    r.live(10, Change::Upsert(2, "b".into()));
    r.live(9, Change::Reset);
    assert!(!r.page(8, vec![(1, "a".into())]));
    assert_eq!(r.view(), (10, vec![(2, "b")]));
}

#[test]
fn duplicate() {
    let mut r = Replica::new(0, vec![]);
    r.live(2, Change::Upsert(1, "first".into()));
    r.live(2, Change::Reset);
    r.live(1, Change::Delete(9));
    r.live(1, Change::Reset);
    assert_eq!(r.view(), (2, vec![(1, "first")]));
}
