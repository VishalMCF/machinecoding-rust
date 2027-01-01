# 36 · Committed change feed
Kenshi · Agent harness · 55–85 minutes

Serve reconnecting observers from a bounded history of committed conversation changes.

## What to know in Rust

- **Bounded queues.** Practice pushing, evicting, and indexing retained items in a `VecDeque`.
- **Revision arithmetic.** Handle empty history and boundaries before subtracting unsigned revisions or converting them to indices.
- **Readable return types.** Use enum variants to separate incremental changes from a snapshot request.

## Contract

- new sets a positive retention limit in commits. commit takes a nonempty list of strings and assigns one consecutive revision starting at 1. Keep only the newest limit commits. At most one million commits occur.
- since takes the last seen revision. Return every newer retained commit in order with its revision and full list of changes. Cursor zero means nothing seen. Return Reset(current revision) if any needed commit was evicted or the cursor is ahead.
- Reading must not consume events. Target work proportional to changes returned, with constant overhead for stale cursors.

## Example · gap

```rust
let mut w = Watch::new(1);
w.commit(vec!["a".into()]);
assert_eq!(w.commit(vec!["b".into(), "c".into()]), 2);
assert_eq!(w.since(0), Feed::Reset(2));
assert_eq!(
    w.since(1),
    Feed::Changes(vec![(2, vec!["b".into(), "c".into()])])
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — When does a reconnecting observer need a complete snapshot?
