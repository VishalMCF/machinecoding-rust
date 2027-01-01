use hook_chain::*;

#[test]
fn pipeline() {
    assert_eq!(
        apply(
            "a",
            &[
                |s| Change::Replace(s.to_uppercase()),
                |s| Change::Replace(format!("{s}!"))
            ]
        ),
        Ok("A!".into())
    );
}

#[test]
fn stop() {
    assert_eq!(
        apply(
            "x",
            &[
                |_| Change::Keep,
                |_| Change::Reject("no".into()),
                |_| panic!()
            ]
        ),
        Err((1, "no".into()))
    );
}

#[test]
fn identity() {
    assert_eq!(apply("π", &[]), Ok("π".into()));
    assert_eq!(
        apply("a", &[|_| Change::Replace(String::new())]),
        Ok(String::new())
    );
}
