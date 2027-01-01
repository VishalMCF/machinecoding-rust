use run_summary::*;

#[test]
fn complete() {
    use Event::*;
    assert_eq!(
        summary(&[Begin, Attempt, Tool(true), Tool(false), End, Attempt]),
        Some((1, 1, 1, true))
    );
}

#[test]
fn replaced() {
    use Event::*;
    assert_eq!(
        summary(&[Begin, Attempt, Begin, Tool(false)]),
        Some((0, 0, 1, false))
    );
}

#[test]
fn absent() {
    assert_eq!(summary(&[Event::End]), None);
}
