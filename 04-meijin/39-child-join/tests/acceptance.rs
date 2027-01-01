use child_join::*;

#[test]
fn quorum() {
    let mut j = Join::new(vec![9, 2, 1], 2);
    assert_eq!(j.finish(1, Some("c".into())), None);
    assert_eq!(
        j.finish(9, Some("a".into())),
        Some(Outcome::Won(vec!["a".into(), "c".into()], vec![2]))
    );
    assert_eq!(j.abort(), None);
}

#[test]
fn impossible() {
    let mut j = Join::new(vec![3, 4, 5], 3);
    assert_eq!(j.finish(4, None), Some(Outcome::Lost(vec![3, 5])));
    assert_eq!(j.finish(5, None), None);
}

#[test]
fn abort() {
    let mut j = Join::new(vec![1, 2, 3], 2);
    j.finish(1, None);
    assert_eq!(j.finish(1, Some("x".into())), None);
    assert_eq!(j.abort(), Some(Outcome::Lost(vec![2, 3])));
}
