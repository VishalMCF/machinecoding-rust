# 20 · Turn stop decision
Chibi · Agent harness · 20–35 minutes

Choose the next action after a provider returns a response.

## What to know in Rust

- **Enum variants with payloads.** Distinguish a decision such as `Dispatch(usize)` from a variant with no data.
- **Boolean control flow.** Practice ordered guards and early returns when several conditions may be true.
- **Equality in tests.** Know what `Debug` and `PartialEq` provide for `assert_eq!`.

## Contract

- Use this priority order. A cancelled run must Stop. A provider failure must Fail. A truncated response must Discard even if it contains apparent calls.
- Otherwise no calls means Answer. If the positive call count exceeds the remaining tool allowance return Limit without dispatching any calls. Otherwise return Dispatch with the count.

## Example · exact

```rust
assert_eq!(decide(false, false, false, 2, 2), Next::Dispatch(2));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why is a partial tool call unsafe to dispatch?
