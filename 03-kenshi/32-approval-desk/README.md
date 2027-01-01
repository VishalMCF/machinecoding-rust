# 32 · Parked tool approvals
Kenshi · Agent harness · 55–85 minutes

Suspend sensitive calls until the user responds or the deadline passes.

## What to know in Rust

- **Ordered deadline indexes.** Compare `BTreeSet` and `BinaryHeap` for selecting deadlines and handling removals.
- **Composite ordering.** Know how tuples order by deadline and then ID, and how `Reverse` changes heap priority.
- **State and time.** Use enums or explicit collections for active and retired requests, with integer timestamps in tests.

## Contract

- park records a unique pending request ID and absolute deadline. Time starts at zero. Reject a reused ID or a deadline at or before current time. Failed attempts consume no IDs.
- resolve takes a pending ID and an allow flag. Return Resume(id) or Deny(id) once and permanently retire the ID. Unknown and retired IDs yield None.
- advance moves time forward to the supplied value and returns newly expired IDs ordered by deadline then ID. Equal or older timestamps do nothing. Expired IDs are permanently retired. Avoid scanning all pending calls on every tick.

## Example · expire

```rust
let mut d = Desk::default();
d.park(9, 3);
d.park(1, 3);
d.park(8, 2);
assert_eq!(d.advance(3), [8, 1, 9]);
assert_eq!(d.resolve(8, true), None);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What protects a fresh call from a late approval?
