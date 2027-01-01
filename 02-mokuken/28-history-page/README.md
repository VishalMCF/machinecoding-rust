# 28 · Transcript paging
Mokuken · Agent harness · 35–55 minutes

Load older transcript entries while new messages arrive.

## What to know in Rust

- **Sorted-slice searches.** Practice `partition_point` or `binary_search` when a cursor may fall between stored values.
- **Safe range arithmetic.** Use clamping or saturating subtraction around a page larger than the eligible range.
- **Borrowed versus owned pages.** Understand when to slice existing IDs and when to copy them into the return value.

## Contract

- Input IDs are strictly increasing and can have gaps. before is an exclusive upper bound, with None meaning the newest end. The page limit is positive.
- Return the newest eligible IDs up to the limit in chronological order. If older eligible entries remain return the first returned ID as the next cursor, otherwise None. Handle cursors absent from the input.
- Use logarithmic search plus work proportional to the page size.

## Example · next

```rust
let (ids, cursor) = page(&[1, 3, 6, 8], None, 2);
assert_eq!(ids, [6, 8]);
assert_eq!(cursor, Some(6));
assert_eq!(page(&[1, 3, 6, 8, 12], cursor, 2), (vec![1, 3], None));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why does an ID cursor tolerate appends better than an offset from the end?
