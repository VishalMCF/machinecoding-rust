# 06 · Event hub
Mokuken · Foundation · 35–55 minutes

Route a published event to matching listener IDs in registration order.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Ordered iteration.** Know which collections preserve insertion order and what happens to indices after a removal.
- **Borrowing during mutation.** Practice collecting output while iterating and using `Vec::retain` for a separate removal step.
- **Registration state.** Use structs and boolean return values to distinguish successful changes from ignored requests.

## Contract

- Start with no listeners. Each listener has a unique active u64 ID, channel and once flag. Reject duplicate IDs with false and preserve the original. Return true for successful registration.
- An exact channel or * matches. Publishing uses a concrete channel. Return each matching ID once in registration order across both kinds.
- Remove matching once listeners before returning. off returns whether the ID existed. Reusing a removed ID creates a fresh registration at the end.

## Example · wildcard

```rust
let mut h = Hub::default();
h.on(9, "*", true);
h.on(2, "done", false);
assert_eq!(h.emit("done"), [9,2]);
assert_eq!(h.emit("done"), [2]);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. How would you preserve ordering if exact and wildcard listeners lived in separate indexes?
