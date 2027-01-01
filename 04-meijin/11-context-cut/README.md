# 11 · Context compaction planner
Meijin · Mastery · 85–120 minutes

Fit a conversation into a model window while keeping complete recent turns.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Nested slices and lifetimes.** Read `&[Turn<'_>]` and understand how a turn borrows its message costs.
- **Integer widening.** Convert counts before arithmetic and review how `u128` can represent sums larger than `u64::MAX`.
- **Iterator and loop state.** Practice folding or updating a running total without collecting intermediate values.

## Contract

- Each turn is a nonempty list of token counts for its messages, oldest turn first. The newest turn must survive. An empty history is legal. Include pinned system cost and reserved response cost in every plan.
- If everything fits the window return Keep, with no summary cost. Otherwise replace a nonempty prefix of whole turns with one summary of fixed cost. Return Cut(k) for the smallest feasible count k of removed turns. If impossible return Blocked.
- A boundary immediately after a turn marked open is illegal because a later turn depends on it. This flag governs only the boundary directly after that turn. Never cut inside a turn. Exact fits are legal.
- Costs are u64 and may overflow when summed. At most one million messages. Use linear time and constant extra storage.

## Example · dependency

```rust
let t = [Turn{costs:&[5],open:true}, Turn{costs:&[2,2],open:false}, Turn{costs:&[3],open:false}];
assert_eq!(plan(&t, 10, 1, 1, 1), Plan::Cut(2));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. Can the first legal cut increase total cost?
