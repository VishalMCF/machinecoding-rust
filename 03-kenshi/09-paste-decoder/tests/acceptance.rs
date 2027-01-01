use paste_decoder::*;

#[test]
fn split_markers() {
    let mut d = Decoder::default();
    assert_eq!(d.feed("a\x1b[20"), [Event::Key('a')]);
    assert!(d.feed("0~π\x1b[").is_empty());
    assert_eq!(d.feed("201~!"), [Event::Paste("π".into()), Event::Key('!')]);
}

#[test]
fn unfinished() {
    let mut d = Decoder::default();
    d.feed("\x1b[200~ab\x1b");
    assert_eq!(d.finish(), [Event::Incomplete("ab\x1b".into())]);
    assert!(d.finish().is_empty());
}

#[test]
fn restart() {
    let mut d = Decoder::default();
    assert_eq!(
        d.feed("\x1b\x1b[200~\x1b[201~"),
        [Event::Key('\x1b'), Event::Paste("".into())]
    );
}

#[test]
fn pending() {
    let mut d = Decoder::default();
    assert!(d.feed("\x1b[").is_empty());
    assert_eq!(d.finish(), [Event::Key('\x1b'), Event::Key('[')]);
}
