use usage_meter::*;

#[test]
fn mixed() {
    assert_eq!(charge(10, 4, 2, [3, 1, 5]), Some(32));
}

#[test]
fn invalid() {
    assert_eq!(charge(1, 2, 0, [0; 3]), None);
}

#[test]
fn wide() {
    assert_eq!(
        charge(u32::MAX, 0, u32::MAX, [u32::MAX; 3]),
        Some(2 * (u32::MAX as u128).pow(2))
    );
}
