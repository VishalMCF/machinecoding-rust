use stream_repair::*;

#[test]
fn gap() {
    let mut s = Stream::default();
    assert_eq!(s.push(2, "c", true), Step::More("".into()));
    assert_eq!(s.push(0, "a", false), Step::More("a".into()));
    assert_eq!(s.push(1, "b", false), Step::Done("bc".into()));
    assert_eq!(s.push(1, "b", false), Step::Closed);
}

#[test]
fn duplicate() {
    let mut s = Stream::default();
    s.push(0, "π", false);
    assert_eq!(s.push(0, "π", false), Step::More(String::new()));
    assert_eq!(s.push(0, "x", false), Step::Fault);
    assert_eq!(s.push(1, "", true), Step::Closed);
}

#[test]
fn retroactive() {
    let mut s = Stream::default();
    s.push(1000000000, "", false);
    assert_eq!(s.push(1, "", true), Step::Fault);
}

#[test]
fn ends() {
    let mut s = Stream::default();
    s.push(3, "", true);
    assert_eq!(s.push(2, "", true), Step::Fault);
}
