# 27 · Partial response buffer
Mokuken · Agent harness · 35–55 minutes

Batch streamed text into updates before committing it to a conversation.

## What to know in Rust

- **UTF-8 boundaries.** Practice finding a safe split point using `is_char_boundary` or `char_indices`.
- **String buffer APIs.** Know what `split_off`, `drain`, and `mem::take` move or copy.
- **Amortized costs.** Compare appending and consuming chunks with repeatedly shifting a long unread suffix.

## Contract

- new takes a positive byte target. Append each valid UTF-8 delta, then emit as many complete chunks as possible. While at least the target number of bytes remain, take the longest nonempty prefix that fits the target. If no scalar fits emit exactly the first scalar.
- Keep the shorter suffix for later. flush returns and clears the pending suffix or None when empty. The buffer remains reusable. Avoid quadratic copying on a large delta.

## Example · across

```rust
let mut b = Buffer::new(3);
assert!(b.push("a").is_empty());
assert_eq!(b.push("bcdefg"), ["abc", "def"]);
assert_eq!(b.flush(), Some("g".into()));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Which boundary allows the emitted byte count to exceed the target?
