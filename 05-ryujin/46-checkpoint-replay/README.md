# 46 · Crash-aware generation replay
Ryūjin · Agent harness · 120–180 minutes

Recover a model turn from its durable event history without trusting volatile progress.

## What to know in Rust

- **Borrowed event matching.** Match on `&Event` and borrow text while validating the sequence.
- **Explicit state and errors.** Use enums for active, failed, and committed states and `Result` to report an indexed error.
- **Buffer ownership.** Know when to clear a draft, move it into a result, or append borrowed text to it.

## Contract

- A nonempty history must start with Begin(attempt 1). Attempts are sequential and the positive limit counts all attempts. An active attempt accepts zero or more Delta strings and ends with either Commit or Fail. Commit publishes exactly its own concatenated text. Fail discards that text and permits a fresh Begin if budget remains.
- Each event carries its attempt number. Reject mismatched IDs, illegal transitions and events after a commit or exhausted failure with Err at the first invalid zero-based event index. Never accept a second Begin over an unfinished attempt.
- After validation an empty history needs Start(1). A committed history returns Answer. An explicit failure returns Start(next) or Exhausted. An unfinished attempt was interrupted by a crash. Return Repair with the Fail event to persist and the optional next attempt number. No next attempt means exhaustion.
- Validate in one pass using space proportional to the largest draft. Add a test that applies the requested repair and reopens the history repeatedly. No attempt number can exceed the u32 limit.

## Example · crash

```rust
use Event::*;
let mut log = vec![Begin(1), Delta(1, "partial".into())];
assert_eq!(recover(&log, 2), Ok(Plan::Repair(Fail(1), Some(2))));
log.push(Fail(1));
assert_eq!(recover(&log, 2), Ok(Plan::Start(2)));
log.extend([Begin(2), Delta(2, "ok".into()), Commit(2)]);
assert_eq!(recover(&log, 2), Ok(Plan::Answer("ok".into())));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why must a crash consume an attempt even when no text arrived?
