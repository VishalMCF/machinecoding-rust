use model_picker::*;

#[test]
fn exact_wins() {
    assert_eq!(
        pick(&[("a", "pro"), ("b", "pro-max")], "pro", Some("b"), &[]),
        Pick::One(0)
    );
}

#[test]
fn ties() {
    let c = &[("a", "x"), ("b", "xx"), ("b", "xy")];
    assert_eq!(pick(c, "x", None, &["a"]), Pick::Ambiguous(vec![1, 2]));
    assert_eq!(pick(c, "a/x", None, &["a"]), Pick::Missing);
}

#[test]
fn provider() {
    let c = &[("a", "x"), ("b", "x")];
    assert_eq!(pick(c, "x", Some("b"), &[]), Pick::One(1));
    assert_eq!(pick(c, "a/x", Some("b"), &[]), Pick::One(0));
}
