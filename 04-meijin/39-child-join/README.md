# 39 · Child task joins
Meijin · Agent harness · 85–120 minutes

Resume a parent when enough child tasks return successfully.

## What to know in Rust

- **State per child.** Use enums to distinguish a pending child, a failed child, and a successful one with text.
- **ID-to-position mappings.** Separate lookup order from launch order, and understand how vector access and hash lookup differ.
- **Ownership at settlement.** Use `Option::take` or `mem::take` to transfer completed data out once.

## Contract

- new receives distinct child IDs in launch order and a required success count between one and the number of children. finish records one success string or failure (None) for a pending child. Ignore unknown IDs and later duplicates.
- As soon as the success threshold is reached return Won containing successful strings in launch order and pending child IDs to cancel in launch order. If success becomes impossible return Lost with pending IDs to cancel. Otherwise return None.
- abort before settlement returns Lost with all pending IDs. Every event after settlement returns None. Target constant expected work per completion until the final linear scan.

## Example · quorum

```rust
let mut j = Join::new(vec![9, 2, 1], 2);
assert_eq!(j.finish(1, Some("c".into())), None);
assert_eq!(
    j.finish(9, Some("a".into())),
    Some(Outcome::Won(vec!["a".into(), "c".into()], vec![2]))
);
assert_eq!(j.abort(), None);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why should the result order be independent of worker completion order?
