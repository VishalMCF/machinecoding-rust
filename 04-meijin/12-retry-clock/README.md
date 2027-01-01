# 12 · Retry clock
Meijin · Mastery · 85–120 minutes

Drive one provider request through retries using a virtual clock.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Enum state machines.** Use exhaustive `match` arms to handle events differently while waiting, running, or terminal.
- **Safe arithmetic.** Compare checked and saturating operations for counters, exponential delays, and deadlines.
- **Deterministic tests.** Pass timestamps as values and assert the action at a boundary without using real timers.

## Contract

- new starts attempt 1 in flight. limit counts retries after the first call. Timestamps are nondecreasing milliseconds. Only a reply for the current in-flight attempt is accepted.
- Ok and Fatal end the request with Succeeded or Failed. Busy(hint) schedules retry number r starting at 1, or returns Failed if exhausted. Delay is max(hint, min(cap, base × 2^(r−1))). Saturate the deadline at u64::MAX.
- Return Wait(absolute deadline) when scheduling. A Tick at or after that deadline launches exactly one next attempt and returns Start(attempt number). No implicit tick on other events. Even zero delay requires a tick.
- Cancel while active returns Cancelled and ends the request. Ignore every other event, including stale replies and all events after termination, with None. Use constant space and no sleeping.

## Example · deadline

```rust
let mut c = Clock::new(1,5,10);
assert_eq!(c.step(2,Event::Result(1,Reply::Busy(12))),Some(Action::Wait(14)));
assert_eq!(c.step(13,Event::Tick),None);
assert_eq!(c.step(14,Event::Tick),Some(Action::Start(2)));
assert_eq!(c.step(14,Event::Result(2,Reply::Busy(0))),Some(Action::Failed));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. Which state prevents a late reply from consuming retry budget?
