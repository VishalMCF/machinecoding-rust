use session_journal::*;

#[test]
fn empty_transaction() {
    let log = [1, 0, 0, 0, 0, 1, 0, 0, 0, 3, 7, 0];
    assert_eq!(recover(&log).unwrap().offset, 10);
}

#[test]
fn binary_value() {
    let log = [
        1, 0, 0, 0, 0, 4, 0, 0, 0, 1, 1, 97, 255, 1, 0, 0, 0, 3, 1, 0, 0, 0, 0, 3, 0, 0, 0, 2, 1,
        97,
    ];
    for end in 0..=log.len() {
        let r = recover(&log[..end]).unwrap();
        if end < 18 {
            assert_eq!(r.offset, 0);
            assert!(r.state.is_empty());
        } else {
            assert_eq!(r.offset, 18);
            assert_eq!(r.state["a"], [255]);
        }
    }
}

#[test]
fn abort() {
    let log = [1, 0, 0, 0, 0, 3, 0, 0, 0, 1, 1, 97, 1, 0, 0, 0, 4];
    let r = recover(&log).unwrap();
    assert!(r.state.is_empty());
    assert_eq!(r.offset, log.len());
}

#[test]
fn corruption() {
    assert_eq!(recover(&[1, 0, 0, 0, 0, 1, 0, 0, 0, 0]), Err(5));
    assert_eq!(recover(&[1, 0, 1, 0]), Err(0));
    assert_eq!(recover(&[1, 0, 0, 0, 3]), Err(0));
    assert_eq!(recover(&[1, 0, 0, 0, 0, 3, 0, 0, 0, 2, 1, 255]), Err(5));
}
