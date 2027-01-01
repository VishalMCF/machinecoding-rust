# 47 · Serializable conversation transactions
Ryūjin · Agent harness · 120–180 minutes

Let concurrent agent tasks edit shared conversation documents with optimistic conflict detection.

## What to know in Rust

- **Snapshots and versions.** Use monotonic revision numbers and practice searching a sorted history with `partition_point`.
- **Deletion versus missing data.** Represent tombstones explicitly and reason about how removals affect conflict checks.
- **Per-transaction maps and sets.** Use scoped borrowing to validate touched keys, then move staged writes into storage.

## Contract

- begin creates a transaction with a globally unique sequential ID starting at 1. It sees the exact committed snapshot at begin plus its own writes. get returns Err(Unknown) for an inactive transaction. Otherwise return the optional owned text. put stages either new text or deletion (None) and returns false only for inactive IDs.
- commit validates every key read or written, including absent keys. If another successful commit wrote any such key since begin, return Conflict and discard the entire transaction. Detect changes even if the value changed back or an absent key was deleted. A conflict retires the ID.
- Otherwise install all staged writes together. Increment the global revision once for a nonempty write set, even on same-value writes. Return the current revision starting at zero. Successful commits retire the ID. abort retires an active ID and returns true exactly once. Counters fit u64.
- begin must take constant time. Avoid copying unrelated keys. Retain historical values only as needed by active snapshots. Provide vacuum to discard obsolete versions and return how many committed key versions it removed. Perform reclamation only on vacuum. For each key keep its latest version including tombstones and the newest version at or before each active snapshot, if present.

## Example · snapshot

```rust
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
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How do you detect a conflict on a key that was absent at the start?
