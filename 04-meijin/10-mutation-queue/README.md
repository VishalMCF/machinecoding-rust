# 10 · File mutation scheduler
Meijin · Mastery · 85–120 minutes

Schedule concurrent writes without letting a later request overtake a conflicting waiter.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Maps, sets, and queues.** Compare `HashMap` for lookup, `HashSet` for deduplication, and ordered collections for deterministic output.
- **Borrowing in stateful updates.** Practice ending a mutable map borrow before updating another record, and avoid references that outlive the operation.
- **Complexity.** Know which collection operations require shifting elements or scanning a queue.

## Contract

- This is a deterministic admission controller. Paths are already canonical, case sensitive keys. Each submission has a globally fresh ID and at least one path. Deduplicate paths within a request.
- submit queues a request. complete removes a running request, regardless of success or failure. cancel removes a waiting request only. Unknown IDs or wrong states have no effect.
- After every operation admit all requests that are earliest outstanding on every path they need. Outstanding includes waiting and running requests. Return only newly started IDs in submission order. Disjoint work can run concurrently. Never acquire a subset of paths.
- Handle 100000 submissions. Avoid rescanning unrelated queues on completion. No threads or filesystem calls.

## Example · blocked neighbor

```rust
let mut s = Scheduler::default();
assert_eq!(s.submit(1,&["a"]), [1]);
assert!(s.submit(2,&["a","b"]).is_empty());
assert!(s.submit(3,&["b"]).is_empty());
assert_eq!(s.submit(4,&["c"]), [4]);
assert_eq!(s.cancel(2), [3]);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. What prevents two overlapping requests from waiting on each other?
