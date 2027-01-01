# 05 · Turn inbox
Mokuken · Foundation · 35–55 minutes

Deliver steering messages before queued follow-ups at safe turn boundaries.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **FIFO collections.** Practice `VecDeque::push_back`, `pop_front`, and `drain`.
- **Ownership transfer.** Move a `String` into a queue and back out without cloning it.
- **Mutable borrowing.** Use a lane enum to select one field for mutation through `&mut self`.

## Contract

- Two independent FIFO queues start empty. push adds an owned message, including empty strings.
- At each poll, choose Steering if available. Otherwise FollowUp is eligible only when idle is true. Return an empty vector if neither qualifies.
- Drain one or all messages from the chosen queue according to all. Never mix queues in one result. clear removes just the specified queue. Aim for amortized constant work per message.

## Example · priority

```rust
let mut q = Inbox::default();
q.push(Lane::FollowUp, "later".into());
q.push(Lane::Steering, "stop".into());
assert_eq!(q.poll(true, true), ["stop"]);
assert_eq!(q.poll(true, false), ["later"]);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. Can continuous steering starve a follow-up?
