use agent_stream::*;

#[test]
fn drain() {
    let (p, mut c) = channel(1);
    p.send("delta".into()).unwrap();
    assert!(p.close("done".into()));
    assert!(!p.close("late".into()));
    assert_eq!(c.recv(), Read::Item("delta".into()));
    assert_eq!(c.recv(), Read::End(Some("done".into())));
    assert_eq!(c.recv(), Read::End(Some("done".into())));
}

#[test]
fn last_handle() {
    let (p, mut c) = channel(1);
    let q = p.clone();
    drop(p);
    q.send("x".into()).unwrap();
    drop(q);
    assert_eq!(c.recv(), Read::Item("x".into()));
    assert_eq!(c.recv(), Read::End(None));
}

#[test]
fn disconnect() {
    let (p, c) = channel(1);
    p.send("a".into()).unwrap();
    let q = p.clone();
    let t = std::thread::spawn(move || q.send("b".into()));
    drop(c);
    assert_eq!(t.join().unwrap(), Err("b".into()));
    assert!(!p.close("".into()));
}

#[test]
fn concurrent() {
    let (p, mut c) = channel(2);
    let t = std::thread::spawn(move || {
        for i in 0..1000 {
            p.send(i.to_string()).unwrap();
        }
    });
    for i in 0..1000 {
        assert_eq!(c.recv(), Read::Item(i.to_string()));
    }
    t.join().unwrap();
    assert_eq!(c.recv(), Read::End(None));
}
