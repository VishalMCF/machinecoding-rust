use call_match::*;

#[test]
fn reorder() {
    assert_eq!(
        align(&[7, 2, 4], &[(4, "c"), (7, "a")]),
        [Some("a".into()), None, Some("c".into())]
    );
}

#[test]
fn first() {
    assert_eq!(
        align(&[1], &[(2, "bad"), (1, ""), (1, "x")]),
        [Some("".into())]
    );
}

#[test]
fn none() {
    assert!(align(&[], &[(1, "x")]).is_empty());
}
