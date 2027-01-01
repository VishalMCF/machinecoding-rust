use agent_options::*;

#[test]
fn override_one() {
    let layer = Layer {
        model: Some(" fast ".into()),
        limit: None,
        stream: Some(false),
    };
    assert_eq!(resolve(&[layer]), ("fast".into(), 1024, false));
}

#[test]
fn defaults() {
    assert_eq!(resolve(&[]), ("local".into(), 1024, true));
}

#[test]
fn inherit() {
    let a = Layer {
        model: Some("a".into()),
        limit: Some(5),
        stream: None,
    };
    let b = Layer {
        model: Some(" ".into()),
        limit: Some(0),
        stream: Some(true),
    };
    assert_eq!(resolve(&[a, b]), ("a".into(), 5, true));
}
