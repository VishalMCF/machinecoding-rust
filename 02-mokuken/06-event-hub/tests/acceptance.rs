use event_hub::*;

#[test]
fn wildcard() {
    let mut h = Hub::default();
    h.on(9, "*", true);
    h.on(2, "done", false);
    assert_eq!(h.emit("done"), [9, 2]);
    assert_eq!(h.emit("done"), [2]);
}

#[test]
fn duplicate() {
    let mut h = Hub::default();
    assert!(h.on(1, "a", true));
    assert!(!h.on(1, "b", false));
    assert!(h.emit("b").is_empty());
    assert_eq!(h.emit("a"), [1]);
    assert!(!h.off(1));
}

#[test]
fn reuse() {
    let mut h = Hub::default();
    h.on(1, "a", false);
    h.on(2, "*", false);
    assert!(h.off(1));
    h.on(1, "a", false);
    assert_eq!(h.emit("a"), [2, 1]);
}
