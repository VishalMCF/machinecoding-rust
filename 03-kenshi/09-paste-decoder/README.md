# 09 · Bracketed paste decoder
Kenshi · Technique · 55–85 minutes

Recognize terminal paste frames even when their delimiters cross input chunks.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Characters and bytes.** Understand Rust's Unicode scalar values and ASCII control-character literals.
- **State across calls.** Use an enum and a struct to separate decoding mode from text still held between chunks.
- **Moving buffered data.** Practice handing off an owned buffer and resetting it with `std::mem::take`.

## Contract

- Start in plain mode. The six ASCII characters ESC [ 2 0 0 ~ start a paste. ESC is one U+001B character and spaces here separate characters. ESC [ 2 0 1 ~ ends it.
- Outside a paste, emit Key per Unicode scalar except the opening marker. Inside, collect everything literally except the closing marker and emit one Paste, even for empty content. Nested openers are literal.
- feed returns all newly determined events immediately. Hold a possible marker prefix across calls. On mismatch reconsider any possible new prefix. finish flushes plain prefixes as keys or an unterminated paste as Incomplete containing its payload including any partial closer. Reset to plain mode.
- Chunks are valid UTF-8. Require linear total time and bounded pending memory outside a paste.

## Example · split markers

```rust
let mut d = Decoder::default();
assert_eq!(d.feed("a\x1b[20"), [Event::Key('a')]);
assert!(d.feed("0~π\x1b[").is_empty());
assert_eq!(d.feed("201~!"), [Event::Paste("π".into()),Event::Key('!')]);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. How can you test that every chunk partition yields the same events?
