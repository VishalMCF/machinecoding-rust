# 45 · Dependency-aware tool runner
Ryūjin · Agent harness · 120–180 minutes

Execute a graph of dependent tool calls with bounded parallelism and deterministic failure propagation.

## What to know in Rust

- **Adjacency lists.** Practice representing edges with nested vectors and validating indices before accessing them.
- **Ordered readiness.** Compare `BinaryHeap<Reverse<usize>>` with ordered sets for choosing the smallest ready ID.
- **Iterative graph traversal.** Use a queue or stack and per-node marks, then reason about the number of times edges are visited.

## Contract

- Each vector position is a job ID and contains its prerequisite IDs. Repeated edges count once. Width is positive. Before any work, reject any out-of-range reference with Invalid, then any cycle with Cycle, even in an unreachable component.
- new returns a runner and initial actions. Fill free slots by starting the lowest ready IDs first. A job becomes ready only after all its prerequisites succeeded. finish accepts only a running ID. Ignore all other events.
- A failed job makes all not-yet-skipped transitive dependents permanently ineligible. Emit Skip for newly affected IDs in ascending numeric order before starting any newly eligible work. Unrelated jobs keep running.
- Emit Done exactly once after every job succeeded, failed or was skipped, including for an empty graph. Avoid recursive traversal. For V jobs and E edges target total O((V + E) log(V + 2)) work over a complete execution with valid events.

## Example · diamond

```rust
use Action::*;
let (mut r, a) = Runner::new(vec![vec![], vec![0], vec![0], vec![1, 2]], 2).unwrap();
assert_eq!(a, [Start(0)]);
assert_eq!(r.finish(0, true), [Start(1), Start(2)]);
assert_eq!(r.finish(2, false), [Skip(3)]);
assert_eq!(r.finish(1, false), [Done]);
assert!(r.finish(1, true).is_empty());
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How do you avoid skipping a shared descendant twice?
