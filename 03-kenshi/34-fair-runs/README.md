# 34 · Fair conversation dispatcher
Kenshi · Agent harness · 55–85 minutes

Share a worker pool across active conversations without running two jobs from one conversation at once.

## What to know in Rust

- **Queue composition.** Combine `VecDeque` for FIFO order with maps for finding conversation and job state.
- **Borrow scopes.** Practice extracting a job from one collection before updating readiness in another.
- **Amortized analysis.** Identify when stale or duplicate queue entries would force repeated work.

## Contract

- submit appends a globally unique job ID to a conversation FIFO. An idle conversation with pending work appears once in a ready queue, joining at the back when first eligible.
- take removes the front ready conversation, starts its oldest job and returns (conversation, job). Return None if no conversation is eligible. The caller controls capacity by deciding when to take.
- finish accepts a running job ID only. Requeue its conversation at the back if it still has pending work. Reject premature and repeated finishes without changing order. Aim for expected amortized constant time.

## Example · rotation

```rust
let mut d = Dispatcher::default();
d.submit(1, 4);
d.submit(1, 5);
d.submit(2, 6);
assert_eq!(d.take(), Some((1, 4)));
assert!(d.finish(4));
assert_eq!(d.take(), Some((2, 6)));
assert_eq!(d.take(), Some((1, 5)));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why does fairness depend on when a conversation rejoins the queue?
