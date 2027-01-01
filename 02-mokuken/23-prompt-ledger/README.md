# 23 · System prompt ledger
Mokuken · Agent harness · 35–55 minutes

Replay changes to named system prompt sections across turns.

## Contract

- Each update pairs a key with optional text. Insert a new key at the end, replace an existing key in place and delete it on None. Deleting an unknown key is harmless.
- Reinsertion after deletion appends at the end. Empty text is a real value. Return ordered owned key and text pairs. Handle up to 10000 updates.

## Example · replace

```rust
assert_eq!(
    replay(&[("z", Some("1")), ("a", Some("2")), ("z", Some("3"))]),
    [("z".into(), "3".into()), ("a".into(), "2".into())]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How can you preserve insertion order without sorting by key?
