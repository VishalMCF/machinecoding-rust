# 43 · Committed tool outbox
Meijin · Agent harness · 85–120 minutes

Deliver committed tool calls to a worker and recover unacknowledged calls after a restart.

## What to know in Rust

- **Durable and transient state.** Model committed records separately from the ready queue and know which data must be owned by each.
- **Batch validation.** Use set membership for repeated IDs and move owned payloads only once their batch is accepted.
- **Queue recovery.** Practice rebuilding a `VecDeque` from ordered records without changing their identities or results.

## Contract

- commit accepts a nonempty ordered batch of (call ID, payload). Reject the entire batch if any ID repeats within it or has ever committed. On success make all calls ready in commit order.
- take returns the first ready ID and owned payload, marking it in flight. ack accepts the first result for any committed ID that has been taken at least once, including late results after restart. Return false otherwise. result borrows the stored string.
- restart simulates losing volatile dispatch state. Rebuild the ready queue from all unacknowledged calls in original commit order. Preserve IDs and payloads for worker deduplication. Never redeliver acknowledged calls. Aim for amortized constant dispatch cost and linear recovery.

## Example · replay

```rust
let mut o = Outbox::default();
o.commit(vec![(9, "a".into()), (2, "b".into())]);
o.take();
o.restart();
assert_eq!(o.take(), Some((9, "a".into())));
assert!(o.ack(9, "ok".into()));
o.restart();
assert_eq!(o.take(), Some((2, "b".into())));
assert_eq!(o.result(9), Some("ok"));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why does a durable outbox still require an idempotent worker?
