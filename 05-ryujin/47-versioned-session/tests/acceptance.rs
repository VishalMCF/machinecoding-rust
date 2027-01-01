use versioned_session::*;

#[test]
fn snapshot() {
    let mut d = Database::default();
    let a = d.begin();
    let b = d.begin();
    d.put(b, "x", Some("v".into()));
    assert_eq!(d.commit(b), Ok(1));
    assert_eq!(d.get(a, "x"), Ok(None));
    d.put(a, "y", Some("z".into()));
    assert_eq!(d.commit(a), Err(Fault::Conflict));
    let c = d.begin();
    assert_eq!(d.get(c, "y"), Ok(None));
}

#[test]
fn vacuum() {
    let mut d = Database::default();
    let a = d.begin();
    d.put(a, "x", Some("1".into()));
    d.commit(a).unwrap();
    let old = d.begin();
    for v in ["2", "3"] {
        let t = d.begin();
        d.put(t, "x", Some(v.into()));
        d.commit(t).unwrap();
    }
    assert_eq!(d.vacuum(), 1);
    assert_eq!(d.get(old, "x"), Ok(Some("1".into())));
    assert!(d.abort(old));
    assert_eq!(d.vacuum(), 1);
    assert_eq!(d.vacuum(), 0);
}

#[test]
fn absent() {
    let mut d = Database::default();
    let a = d.begin();
    let b = d.begin();
    d.put(a, "x", None);
    d.commit(a).unwrap();
    d.put(b, "x", Some("v".into()));
    assert_eq!(d.commit(b), Err(Fault::Conflict));
    assert_eq!(d.commit(b), Err(Fault::Unknown));
}

#[test]
fn local() {
    let mut d = Database::default();
    let t = d.begin();
    d.put(t, "x", Some("a".into()));
    assert_eq!(d.get(t, "x"), Ok(Some("a".into())));
    assert!(d.abort(t));
    assert!(!d.abort(t));
    let t = d.begin();
    assert_eq!(d.commit(t), Ok(0));
}
