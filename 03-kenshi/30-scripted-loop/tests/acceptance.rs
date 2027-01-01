use scripted_loop::*;

#[test]
fn round_trip() {
    let script = [
        Reply::Call("up".into(), "hi".into()),
        Reply::Answer("ok".into()),
    ];
    let (log, end) = run("go", &script, &[("up", str::to_uppercase)], 2);
    assert_eq!(end, End::Answered);
    assert_eq!(
        log,
        [
            Entry::User("go".into()),
            Entry::Call("up".into(), "hi".into()),
            Entry::Result("HI".into()),
            Entry::Answer("ok".into())
        ]
    );
}

#[test]
fn limit() {
    assert_eq!(run("x", &[], &[], 0).1, End::Limit);
    assert_eq!(run("x", &[], &[], 1).1, End::Exhausted);
}

#[test]
fn unknown() {
    let (log, end) = run("x", &[Reply::Call("x".into(), "".into())], &[], 1);
    assert_eq!(log.last(), Some(&Entry::Result("unknown tool".into())));
    assert_eq!(end, End::Limit);
}

#[test]
fn early() {
    let script = [
        Reply::Answer("ok".into()),
        Reply::Call("fail".into(), "".into()),
    ];
    assert_eq!(
        run("x", &script, &[("fail", |_| panic!())], 2).1,
        End::Answered
    );
}
