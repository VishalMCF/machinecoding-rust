# 24 · Provider session reuse
Mokuken · Agent harness · 35–55 minutes

Reuse provider connections until the conversation switches models.

## Contract

- Each conversation owns at most one binding to a provider and model pair. bind returns the current session ID for an identical pair or replaces the binding with a new ID.
- Allocate consecutive IDs starting at 1 across the pool. Never reuse released IDs. release returns the removed ID or None. Names are case sensitive. Assume fewer than a million allocations.

## Example · reuse

```rust
let mut p = Pool::default();
assert_eq!(p.bind(1, "x", "a"), 1);
assert_eq!(p.bind(1, "x", "a"), 1);
assert_eq!(p.bind(1, "x", "b"), 2);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What happens if two conversations use identical settings?
