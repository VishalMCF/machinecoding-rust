# 44 · Structured subagent cancellation
Ryūjin · Agent harness · 120–180 minutes

Coordinate cancellation across a changing tree of foreground and detached agent tasks.

## What to know in Rust

- **Arena-style trees.** Use IDs or indices to model parent-child links without nested recursive ownership.
- **Explicit traversal stacks.** Practice writing depth-first postorder iteratively while preserving sibling order.
- **Scoped borrows.** Learn how to update a task and account for that update in its parent without holding overlapping mutable borrows.

## Contract

- spawn adds a globally fresh task ID under a running parent or as a root. Reject missing, cancelling or completed parents. A detached edge means the child and its descendants survive cancellation of that parent. The child can still be cancelled directly.
- abort on a running task marks it and all reachable running descendants through attached edges as cancelling. Return only newly marked IDs in depth-first postorder, siblings visited in spawn order. Already cancelling subtrees need no further traversal. Unknown, completed or already cancelling targets return an empty list.
- finish may complete a running or cancelling task only when every directly attached child has finished. Detached children never block completion. On success return true and prevent ID reuse. state reports Running, Cancelling, Done or None for unknown IDs.
- Support 100000 nested tasks without recursive traversal or teardown. Aim for constant expected spawn and finish costs. Across all aborts visit each task and edge only a bounded number of times.

## Example · detach

```rust
let mut t = Tree::default();
t.spawn(1, None, false);
t.spawn(2, Some(1), true);
t.spawn(3, Some(1), false);
t.spawn(4, Some(3), false);
assert_eq!(t.abort(1), [4, 3, 1]);
assert_eq!(t.state(2), Some(State::Running));
assert!(!t.finish(1));
assert!(t.finish(4));
assert!(t.finish(3));
assert!(t.finish(1));
assert_eq!(t.abort(2), [2]);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How can you keep completion checks cheap for a parent with thousands of children?
