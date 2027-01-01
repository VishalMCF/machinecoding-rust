# 13 · Parallel tool batch
Ryūjin · Legend · 120–180 minutes

Coordinate parallel tools and exclusive calls while publishing results in request order.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Indexed state.** Use enums with owned payloads to distinguish a skipped call from a completed call with empty output.
- **Moving out of indexed storage.** Practice `Option::take` and use short-lived borrows when advancing multiple cursors.
- **Vector capacity and work bounds.** Know the cost of scanning a range, removing its first element, or indexing directly.

## Contract

- Input is a fixed list of modes. Call IDs are zero-based positions. Width is positive. new returns the controller and the initial actions. Immediately fill free slots in order. A Serial call waits for all earlier calls to finish, then runs alone. Never bypass it.
- finish accepts only a running ID. A normal completion stores its string. Emit Publish for the longest newly available contiguous prefix of results in ID order, then emit Start for newly eligible calls. A buffered result consumes no slot.
- If halt is true on an accepted completion, keep its result, stop admissions, emit Cancel for all other running IDs ascending and mark those and all unstarted IDs as skipped (None). Preserve already completed results. Emit cancellations before publications.
- Emit Done exactly once after publishing every result, including for an initially empty batch. Stale, duplicate and premature completions emit nothing. Use a deterministic controller without threads. Target linear total work across valid events and O(1) for invalid events.

## Example · out of order

```rust
use Action::*;
use Mode::*;
let (mut b, actions) = Batch::new(vec![Parallel,Parallel,Parallel],2);
assert_eq!(actions,[Start(0),Start(1)]);
assert_eq!(b.finish(1,"b".into(),false),[Start(2)]);
assert_eq!(b.finish(0,"a".into(),false),[Publish(0,Some("a".into())),Publish(1,Some("b".into()))]);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. How do you separate admission order from publication order?
