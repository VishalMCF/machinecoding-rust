# 14 · Crash-safe session journal
Ryūjin · Legend · 120–180 minutes

Recover committed key-value updates from a log interrupted at any byte.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Byte slices.** Read fixed-size fields using slice bounds, `TryInto`, and `u32::from_le_bytes`.
- **Fallible UTF-8.** Know when to use `std::str::from_utf8` for a key and when bytes should remain a `Vec<u8>`.
- **Owned transaction data.** Practice staging changes in a separate value, moving them at commit, and using `BTreeMap` for sorted output.

## Contract

- Use an in-memory byte log. Each frame is a 4-byte little-endian u32 body length followed by that many bytes. Maximum body length is 65536. Empty bodies are invalid. Body byte zero is a tag. Tags 0 (begin), 3 (commit) and 4 (abort) take no payload. Tag 1 (put) has a one-byte key length, key bytes and remaining value bytes. Tag 2 (delete) has a one-byte key length and exactly the key bytes.
- Keys are nonempty UTF-8. Values are arbitrary bytes, possibly empty. Begin only outside a transaction. Every other tag requires an open transaction. Commit applies changes in order, abort discards them. Delete of an absent key succeeds. Later writes win.
- Return sorted final state and safe append offset immediately after the last commit or abort, initially zero. Discard any unclosed transaction. Ignore a partial trailing header or incomplete body with valid declared length. Validate length as soon as the header is complete. Validate tags, payload and sequencing only on complete frames.
- On the first invalid frame return Err with its header byte offset. Never scan ahead to resynchronize. Process in one forward pass with memory proportional to live state and the current transaction. No disk or serialization crate.
- Add a test that truncates a valid multi-transaction log at every byte and checks recovery, then appends another transaction at the returned offset.

## Example · empty transaction

```rust
let log = [1,0,0,0,0, 1,0,0,0,3, 7,0];
assert_eq!(recover(&log).unwrap().offset,10);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. Why can a complete frame still be unsafe as an append boundary?
