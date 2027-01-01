use submission_book::*;

#[test]
fn duplicate() {
    let mut b = Book::default();
    assert_eq!(b.submit(1, "a", "run"), Receipt::Fresh(1));
    assert_eq!(b.submit(1, "a", "run"), Receipt::Replay(1));
}

#[test]
fn conflict() {
    let mut b = Book::default();
    b.submit(1, "a", "x");
    assert_eq!(b.submit(1, "a", "x "), Receipt::Conflict);
    assert_eq!(b.submit(1, "a", "x"), Receipt::Replay(1));
    assert_eq!(b.submit(1, "b", "y"), Receipt::Fresh(2));
}

#[test]
fn scope() {
    let mut b = Book::default();
    b.submit(1, "a", "x");
    assert_eq!(b.submit(2, "a", "y"), Receipt::Fresh(2));
}
