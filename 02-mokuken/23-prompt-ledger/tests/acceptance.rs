use prompt_ledger::*;

#[test]
fn replace() {
    assert_eq!(
        replay(&[("z", Some("1")), ("a", Some("2")), ("z", Some("3"))]),
        [("z".into(), "3".into()), ("a".into(), "2".into())]
    );
}

#[test]
fn reinsert() {
    assert_eq!(
        replay(&[
            ("a", Some("x")),
            ("b", Some("y")),
            ("a", None),
            ("a", Some(""))
        ]),
        [("b".into(), "y".into()), ("a".into(), "".into())]
    );
}

#[test]
fn missing() {
    assert!(replay(&[("a", None)]).is_empty());
}
