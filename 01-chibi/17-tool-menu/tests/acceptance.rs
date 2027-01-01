use tool_menu::*;

#[test]
fn filter() {
    assert_eq!(
        menu(&[("fs", "read"), ("fs", "write")], &["fs"], &["fs.write"]),
        ["fs.read"]
    );
}

#[test]
fn unique() {
    assert_eq!(
        menu(&[("z", "a"), ("b", "a"), ("z", "a")], &["b", "z"], &[]),
        ["z.a", "b.a"]
    );
}

#[test]
fn disabled() {
    assert!(menu(&[("fs", "read")], &["FS"], &[]).is_empty());
}
