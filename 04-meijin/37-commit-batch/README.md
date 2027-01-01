# 37 · Atomic turn commits
Meijin · Agent harness · 85–120 minutes

Commit transcript entries and document changes together under optimistic revision checks.

## What to know in Rust

- **Ownership of staged operations.** Use `Vec<Op>` and pattern matching to move strings into temporary state when appropriate.
- **Borrowed views.** Return a slice or `Option<&str>` tied to the committed store instead of copying it.
- **Fallible batch updates.** Practice `Result` and early returns while keeping fallible validation separate from committed mutations.

## Contract

- One conversation starts at revision zero with an empty transcript and document map. apply receives the expected revision and ordered operations. A stale revision returns Stale before examining operations.
- Append adds text, Put replaces or creates a key, and Check compares the current optional value against an expected one. Checks observe preceding writes in the batch. On the first mismatch return Failed(index) using zero-based positions and roll back the entire batch.
- On success increment revision once even for an empty batch and return it. view returns revision and borrowed transcript. get reads a committed value. No revision overflow. Work and temporary storage must not scale with untouched history.

## Example · rollback

```rust
use Op::*;
let mut s = Store::default();
assert_eq!(
    s.apply(
        0,
        vec![
            Append("a".into()),
            Put("k".into(), "v".into()),
            Check("k".into(), None)
        ]
    ),
    Err(Fault::Failed(2))
);
assert_eq!(s.view(), (0, &[][..]));
assert_eq!(s.get("k"), None);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How can you stage writes without cloning the entire conversation?
