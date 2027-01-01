# 19 · Active conversation window
Chibi · Agent harness · 20–35 minutes

Choose the messages visible to the next model call after a reset.

## What to know in Rust

- **Index-aware iteration.** Practice `enumerate`, `rposition`, and iterating over a subslice without losing its original offset.
- **Pattern matching.** Use `matches!` or an exhaustive match to decide which entry kinds are visible.
- **Optional boundaries.** Use `Option<usize>` to represent whether a reset exists.

## Contract

- Entries are chronological. Reset removes all earlier context, including prior system messages. Note is internal and never visible.
- Return the original zero-based indices of System, User and Assistant entries after the last reset, in order. If no reset exists consider the entire input.

## Example · restart

```rust
use Entry::*;
assert_eq!(visible(&[User, Reset, System, Note, Assistant]), [2, 4]);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How can you avoid allocating space for discarded history?
