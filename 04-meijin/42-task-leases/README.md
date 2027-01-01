# 42 · Worker leases
Meijin · Agent harness · 85–120 minutes

Prevent stale workers from publishing results after a reassignment.

## What to know in Rust

- **Deadline ordering and replacement.** Study ordered tuple keys and how an ordered set supports removal of an existing deadline.
- **Mutable indexes.** Use short borrow scopes to update job state and its corresponding lease or queue entry together.
- **Stale data and space use.** Compare removing old keys on renewal with retaining stale records for later checks.

## Contract

- submit creates a job once and adds it to a FIFO queue. claim takes the oldest waiting job and returns its ID and a globally increasing lease token starting at 1. Tokens never wrap. The lease expires at current time plus the positive duration. Time starts at zero and sums fit u64.
- advance moves the clock forward and appends newly expired jobs behind existing waiters ordered by deadline then token. Return those job IDs. Ignore backward ticks. renew accepts only a current lease and replaces its deadline with now plus duration.
- finish accepts a current lease once and retires that job forever. Old tokens, queued jobs and settled jobs cannot be renewed or finished. Avoid full scans on advance and bound storage by unique jobs plus live leases.

## Example · stale

```rust
let mut l = Leases::default();
l.submit(7);
assert_eq!(l.claim(2), Some((7, 1)));
assert_eq!(l.advance(2), [7]);
assert_eq!(l.claim(5), Some((7, 2)));
assert!(!l.finish(7, 1));
assert!(l.finish(7, 2));
assert!(!l.submit(7));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How does renewal affect a previously scheduled expiration?
