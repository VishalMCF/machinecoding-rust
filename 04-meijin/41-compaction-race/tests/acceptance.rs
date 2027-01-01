use compaction_race::*;

#[test]
fn append_during() {
    let mut c = Context::default();
    c.append("a".into());
    c.append("b".into());
    assert_eq!(c.begin(2), Some((1, vec!["a".into(), "b".into()])));
    c.append("c".into());
    assert!(c.finish(1, "ab".into()));
    assert_eq!(c.view(), ["ab", "c"]);
}

#[test]
fn race() {
    let mut c = Context::default();
    c.append("x".into());
    c.begin(1);
    c.begin(1);
    assert!(c.finish(2, "y".into()));
    assert!(!c.finish(1, "z".into()));
    assert!(!c.finish(2, "z".into()));
}

#[test]
fn reset() {
    let mut c = Context::default();
    assert_eq!(c.begin(0), None);
    c.append("x".into());
    c.begin(1);
    c.reset();
    c.append("x".into());
    assert!(!c.finish(1, "y".into()));
    assert_eq!(c.begin(1).unwrap().0, 2);
}
