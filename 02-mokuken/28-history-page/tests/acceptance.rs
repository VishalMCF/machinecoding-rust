use history_page::*;

#[test]
fn next() {
    let (ids, cursor) = page(&[1, 3, 6, 8], None, 2);
    assert_eq!(ids, [6, 8]);
    assert_eq!(cursor, Some(6));
    assert_eq!(page(&[1, 3, 6, 8, 12], cursor, 2), (vec![1, 3], None));
}

#[test]
fn gap() {
    assert_eq!(page(&[0, 3, 9], Some(7), 1), (vec![3], Some(3)));
}

#[test]
fn empty() {
    assert_eq!(page(&[0], Some(0), 4), (vec![], None));
}
