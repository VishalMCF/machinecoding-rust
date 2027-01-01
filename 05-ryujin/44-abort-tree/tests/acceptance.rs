use abort_tree::*;

#[test]
fn detach() {
    let mut t = Tree::default();
    t.spawn(1, None, false);
    t.spawn(2, Some(1), true);
    t.spawn(3, Some(1), false);
    t.spawn(4, Some(3), false);
    assert_eq!(t.abort(1), [4, 3, 1]);
    assert_eq!(t.state(2), Some(State::Running));
    assert!(!t.finish(1));
    assert!(t.finish(4));
    assert!(t.finish(3));
    assert!(t.finish(1));
    assert_eq!(t.abort(2), [2]);
}

#[test]
fn overlap() {
    let mut t = Tree::default();
    t.spawn(1, None, false);
    t.spawn(9, Some(1), false);
    t.spawn(2, Some(1), false);
    assert_eq!(t.abort(9), [9]);
    assert_eq!(t.abort(1), [2, 1]);
    assert!(t.abort(1).is_empty());
    assert!(!t.spawn(4, Some(9), true));
}

#[test]
fn retired() {
    let mut t = Tree::default();
    assert!(!t.spawn(1, Some(2), false));
    assert!(t.spawn(1, None, false));
    assert!(t.finish(1));
    assert!(!t.spawn(1, None, false));
    assert_eq!(t.state(1), Some(State::Done));
}

#[test]
fn deep() {
    let mut t = Tree::default();
    for id in 0..100000 {
        assert!(t.spawn(id, if id == 0 { None } else { Some(id - 1) }, false));
    }
    assert_eq!(t.abort(0).len(), 100000);
}
