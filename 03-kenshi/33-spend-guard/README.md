# 33 · Concurrent spend reservations
Kenshi · Agent harness · 55–85 minutes

Reserve a shared conversation budget before dispatching parallel model calls.

## What to know in Rust

- **Accounting with unsigned types.** Check bounds before subtraction and review checked addition near `u64::MAX`.
- **Map state transitions.** Practice reading a record, validating an update, and removing or replacing it only after validation.
- **Invariant tests.** Verify the available amount after sequences of failed, successful, and repeated operations.

## Contract

- Start with a fixed u64 budget. available excludes settled charges and active reservations. reserve accepts a fresh request ID and maximum charge only if it fits. Zero is valid.
- settle replaces an active reservation with its actual charge, refunding the difference. Reject an overcharge and keep the reservation active. cancel releases an active reservation in full.
- All changes return success flags. Unknown, duplicate or retired IDs cannot change accounting. A rejected initial reservation does not consume its ID. Target expected constant time with overflow-safe arithmetic.

## Example · refund

```rust
let mut b = Budget::new(10);
assert!(b.reserve(1, 8));
assert!(!b.reserve(2, 3));
assert!(b.settle(1, 5));
assert!(b.reserve(2, 3));
assert_eq!(b.available(), 2);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What invariant keeps parallel callers within the budget?
