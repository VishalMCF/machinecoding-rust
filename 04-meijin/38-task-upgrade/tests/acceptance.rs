use task_upgrade::*;

#[test]
fn chain() {
    let t = Task {
        kind: "a".into(),
        version: 1,
        payload: "x".into(),
    };
    assert_eq!(
        upgrade(
            &[t],
            &[("a", 3)],
            &[
                ("a", 2, |s| Some(format!("{s}2"))),
                ("a", 1, |s| Some(format!("{s}1")))
            ]
        ),
        [Status::Ready(3, "x12".into())]
    );
}

#[test]
fn gap() {
    let t = Task {
        kind: "a".into(),
        version: 0,
        payload: "".into(),
    };
    assert_eq!(
        upgrade(&[t], &[("a", 2)], &[("a", 0, |_| Some("ok".into()))]),
        [Status::Blocked(1)]
    );
}

#[test]
fn versions() {
    let t = Task {
        kind: "x".into(),
        version: 4,
        payload: "p".into(),
    };
    assert_eq!(upgrade(&[t.clone()], &[], &[]), [Status::Missing]);
    assert_eq!(upgrade(&[t.clone()], &[("x", 2)], &[]), [Status::TooNew]);
    assert_eq!(
        upgrade(&[t], &[("x", 5)], &[("x", 4, |_| None)]),
        [Status::Blocked(4)]
    );
}
