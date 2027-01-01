# 49 · Virtual-time harness simulator
Ryūjin · Agent harness · 120–180 minutes

Build a deterministic test harness that reproduces races between model completions, timeouts and cancellation.

## What to know in Rust

- **Priority queues and tie-breaking.** Practice ordering timestamped records with tuple keys, `Reverse`, or a consistent `Ord` implementation.
- **Event identity.** Use IDs and attempt counters in event types so late callbacks can be identified unambiguously.
- **Virtual time in tests.** Use arithmetic and scripted inputs to test simultaneous events without depending on OS scheduling.

## Contract

- Each input job is a separate conversation identified by its zero-based position. All jobs arrive at time zero in input order. Each has a list of scripted attempt durations and success flags, a positive timeout per attempt and an optional absolute cancel time. Lists are nonempty, durations are positive, and all times and sums fit u64.
- Use a FIFO wait queue and a positive worker limit. Fill free slots after processing events at the current timestamp. Starting a job emits Start(job, attempt) with one-based attempts. An attempt succeeds only if its flag is true and it finishes strictly before its timeout. At the earlier of completion and timeout release the slot. Emit Success on success. Otherwise append the job to the queue and emit Retry if another scripted attempt exists, or emit Failed.
- At each timestamp first cancel all unfinished jobs due for cancellation in ascending ID order, including queued jobs. Emit Cancel once each and release occupied slots. Then process all remaining due attempts in ascending job ID order. Only then schedule work. Ignore stale events from prior attempts. No cancellation after terminal events.
- Return a chronological trace of timestamp and event pairs. Use virtual time only and jump directly between events. For N total scripted attempts target O(N log(N + 1)) time. Add a scenario in which an old completion coincides with the next attempt.

## Example · timeout

```rust
use Event::*;
let a = Job {
    attempts: vec![(3, true), (1, true)],
    timeout: 3,
    cancel: None,
};
let b = Job {
    attempts: vec![(1, true)],
    timeout: 2,
    cancel: None,
};
assert_eq!(
    simulate(&[a, b], 1),
    [
        (0, Start(0, 1)),
        (3, Retry(0)),
        (3, Start(1, 1)),
        (4, Success(1)),
        (4, Start(0, 2)),
        (5, Success(0))
    ]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What tie-breaking rules make a failing schedule reproducible?
