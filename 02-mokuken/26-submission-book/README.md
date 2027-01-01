# 26 · Idempotent submissions
Mokuken · Agent harness · 35–55 minutes

Prevent a retried client request from starting another agent run.

## Contract

- A submission is keyed by conversation ID and client token. Its text is compared byte for byte. Assign global sequential run IDs starting at 1 for fresh keys.
- Return Fresh(id) on first use, Replay(id) for identical text and Conflict for changed text. Never overwrite a stored submission or consume an ID on a conflict or replay. At most a million requests.

## Example · duplicate

```rust
let mut b = Book::default();
assert_eq!(b.submit(1, "a", "run"), Receipt::Fresh(1));
assert_eq!(b.submit(1, "a", "run"), Receipt::Replay(1));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why must a reused token be scoped to a conversation?
