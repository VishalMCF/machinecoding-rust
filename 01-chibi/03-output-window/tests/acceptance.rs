use output_window::*;

#[test]
fn byte_boundary() {
    assert_eq!(
        window(&["π", "a", "zz"], Side::Head, 3, 4),
        ("π\na".into(), 1)
    );
}

#[test]
fn tail() {
    assert_eq!(
        window(&["1", "2", "3"], Side::Tail, 2, 9),
        ("2\n3".into(), 1)
    );
}

#[test]
fn blocked() {
    assert_eq!(window(&["a", "π"], Side::Tail, 3, 1), ("".into(), 2));
    assert_eq!(window(&["", "x"], Side::Head, 1, 0), ("".into(), 1));
}
