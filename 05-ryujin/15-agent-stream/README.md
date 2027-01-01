# 15 · Bounded agent stream
Ryūjin · Legend · 120–180 minutes

Build a thread-safe event stream with backpressure, a final result and cancellation.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Shared ownership and synchronization.** Understand `Arc`, `Mutex`, and why a `Condvar` wait must recheck its predicate.
- **Thread safety and cleanup.** Understand `Send`, `Sync`, `Clone`, and `Drop`, especially when dropping the final handle must wake a waiter.
- **Threaded tests.** Practice with `thread::spawn`, `Barrier`, and bounded waits in the test harness.

## Contract

- channel takes a positive capacity. Producer handles are cloneable and Send + Sync. A single Consumer is Send. Use safe std synchronization primitives without external crates or prebuilt channels.
- send blocks while the buffer is full and open. Return Ok once enqueued. Deliver FIFO by enqueue order and preserve each producer’s order. recv blocks while empty and open. A receive that frees space must wake a waiting sender.
- The first close wins and returns true. It records a final string, stops admission and wakes all waiters. Later closes return false. Reject blocked and future sends with Err containing their original value. Drain accepted events before returning End(final string) on every subsequent receive.
- Dropping the last producer while open acts like close with End(None). Dropping the consumer discards buffered events, rejects sends and makes future closes return false. Wake every blocked sender. Racing operations must behave like some serial order respecting completed calls.
- No busy loops, sleeps or background worker threads. Buffer at most capacity accepted events. Add tests with barriers for simultaneous close attempts and multiple blocked senders. Include a timeout in your test harness to expose deadlock.

## Example · drain

```rust
let (p,mut c) = channel(1);
p.send("delta".into()).unwrap();
assert!(p.close("done".into()));
assert!(!p.close("late".into()));
assert_eq!(c.recv(),Read::Item("delta".into()));
assert_eq!(c.recv(),Read::End(Some("done".into())));
assert_eq!(c.recv(),Read::End(Some("done".into())));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. Which state changes must be visible before a waiter wakes?
