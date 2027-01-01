# 01 · Editor kill ring
Chibi · Initiation · 20–35 minutes

Let an editor recover deleted text and cycle through earlier deletions.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Ownership of strings.** Know when to accept `&str`, store a `String`, or return a borrowed view of stored text.
- **Mutable methods and enums.** Use `&mut self` for state changes and `match` for the three insertion modes.
- **Double-ended queues.** Compare `Vec` and `VecDeque` for moving entries between opposite ends.

## Contract

- Start empty. Ignore empty text. New makes a separate newest entry. Append and Prepend merge into the newest entry, creating one if empty.
- peek borrows the newest entry without changing it. Return None when empty.
- rotate moves the newest entry to the oldest position. Zero or one entry stays unchanged. Repeated values are distinct. Aim for constant-time rotation.

## Example · backward delete

```rust
let mut r = Ring::default();
r.push("world", Mode::New);
r.push("hello ", Mode::Prepend);
assert_eq!(r.peek(), Some("hello world"));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. What stays valid when a borrowed entry is visible?
