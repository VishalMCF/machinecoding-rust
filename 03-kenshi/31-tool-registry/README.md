# 31 · Atomic registry reload
Kenshi · Agent harness · 55–85 minutes

Replace a live extension registry without changing tools already captured by a turn.

## Contract

- A registry starts at version zero with an empty map. reload takes a complete ordered list of name and handler label pairs. Reject the first blank name, blank handler or duplicate name with its zero-based index. Blank means whitespace only. Otherwise compare and store exact strings.
- On success replace all entries and return the incremented version even when unchanged. Failed reloads leave both version and tools intact. There are fewer than a million reloads.
- snapshot returns an owned handle in constant time. It must remain readable after future reloads and after the registry is dropped. lookup returns a borrowed handler label. Expose the captured version via version().

## Example · frozen

```rust
let mut r = Registry::default();
assert_eq!(r.reload(&[("read", "v1")]), Ok(1));
let s = r.snapshot();
r.reload(&[("read", "v2")]).unwrap();
assert_eq!(s.lookup("read"), Some("v1"));
assert_eq!(r.snapshot().version(), 2);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Which data can snapshots safely share?
