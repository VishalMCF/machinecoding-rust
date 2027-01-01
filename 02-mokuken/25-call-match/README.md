# 25 · Tool result matching
Mokuken · Agent harness · 35–55 minutes

Pair unordered tool responses with their original requests.

## What to know in Rust

- **ID lookup versus output order.** Use `HashMap` for lookup and a slice or vector to preserve request order.
- **First-write behavior.** Practice `HashMap::entry` and reason about which insertions should leave existing values intact.
- **Optional owned text.** Keep `None` distinct from `Some(String::new())`.

## Contract

- The requested list contains unique call IDs. Results arrive as ID and text pairs. The first result for each requested ID fills its slot. Ignore unknown IDs and subsequent duplicates.
- Return one optional owned string per request in request order. Preserve empty output as present. Target expected linear time for 100000 calls.

## Example · reorder

```rust
assert_eq!(
    align(&[7, 2, 4], &[(4, "c"), (7, "a")]),
    [Some("a".into()), None, Some("c".into())]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How do you distinguish a missing result from successful empty output?
