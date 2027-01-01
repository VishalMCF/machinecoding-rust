# 40 · Stream fragment reassembly
Meijin · Agent harness · 85–120 minutes

Reassemble out-of-order provider fragments and detect inconsistent retransmissions.

## What to know in Rust

- **Sparse storage.** Understand why a map keyed by index can represent large gaps efficiently.
- **Equality and ownership.** Compare both fields of a fragment and distinguish stored evidence from newly emitted owned text.
- **Incremental processing.** Use a cursor and explicit terminal states to avoid reprocessing an already delivered prefix.

## Contract

- A stream consists of UTF-8 text fragments numbered from zero. push receives an index, text and a last flag. A final fragment declares the greatest allowed index. Empty text is valid.
- For each valid arrival return More with newly contiguous text from the first undelivered index, possibly empty. Return Done with only the newly contiguous text when the whole declared range has arrived. Exact duplicate fragments emit More with empty text before completion.
- Conflicting copies of an index, two distinct final indices or any index above a known or newly declared end yield Fault immediately. Fault and Done are terminal. Later arrivals yield Closed. Store sparse indices up to a billion without allocating for gaps. Retain enough data to check delivered copies.

## Example · gap

```rust
let mut s = Stream::default();
assert_eq!(s.push(2, "c", true), Step::More("".into()));
assert_eq!(s.push(0, "a", false), Step::More("a".into()));
assert_eq!(s.push(1, "b", false), Step::Done("bc".into()));
assert_eq!(s.push(1, "b", false), Step::Closed);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What evidence must remain after a fragment is delivered?
