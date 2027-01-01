# 35 · Conversation forks
Kenshi · Agent harness · 55–85 minutes

Branch a transcript at a historical entry and let each branch grow independently.

## What to know in Rust

- **Shared immutable records.** Compare reference-counted values with arena-style storage addressed by index.
- **Lifetime relationships.** Practice returning views borrowed from the history and using owned inputs when appending.
- **Deep data structures.** Understand how recursively linked ownership can make even dropping a deep history recursive.

## Contract

- Start with conversation 0 and no entries. append adds owned text to an existing conversation and returns true, or false for an unknown one. fork creates a fresh conversation from the first count entries of an existing one.
- Reject an unknown source, reused destination or excessive count atomically. Empty prefixes are valid. Nested forks see the inherited entries. Later writes to any branch must leave the others unchanged.
- read returns chronological borrowed text or None for an unknown conversation. Store each appended text only once. Append in amortized constant time and support histories of 100000 entries without recursive teardown.

## Example · branch

```rust
let mut h = History::default();
h.append(0, "a".into());
h.append(0, "b".into());
assert!(h.fork(0, 1, 1));
h.append(1, "c".into());
assert_eq!(h.read(0), Some(vec!["a", "b"]));
assert_eq!(h.read(1), Some(vec!["a", "c"]));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How can branches share text without sharing their mutable tails?
