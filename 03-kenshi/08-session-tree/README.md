# 08 · Session tree
Kenshi · Technique · 55–85 minutes

Switch between conversation branches without copying prior messages.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Indexed ownership.** Practice storing records under stable IDs and representing an absent parent with `Option`.
- **Borrowed return values.** Understand how a returned `Vec<&str>` borrows its strings from `&self`.
- **Iterative traversal.** Walk parent links with a loop and reverse collected results when needed for chronological order.

## Contract

- Start at an implicit root with no ID. append creates a child of the current cursor and selects it. Reject any globally reused ID with false and leave the cursor unchanged. All u64 IDs are legal.
- select(None) returns to root. select(Some(id)) visits an existing node. Return false on unknown ID without moving, true on success.
- path returns borrowed messages from oldest ancestor through cursor. children lists immediate child IDs of the cursor in creation order. Target expected constant time for append and select, linear in result size for reads. Support depth 100000 without recursion.

## Example · fork

```rust
let mut s = Session::default();
s.append(1,"ask".into());
s.append(9,"first".into());
s.select(Some(1));
s.append(2,"second".into());
assert_eq!(s.path(), ["ask","second"]);
s.select(Some(1));
assert_eq!(s.children(), [9,2]);
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. How much storage does adding a sibling require?
