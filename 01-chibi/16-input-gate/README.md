# 16 · Submission gate
Chibi · Agent harness · 20–35 minutes

Decide how a conversation should handle a new user message.

## What to know in Rust

- **Borrowed text.** Use `&str`, `trim`, and `is_empty` to validate input without copying.
- **Control flow.** Practice early returns and exhaustive matches over policy variants.
- **Table-driven tests.** Use a list of inputs and expected enum values to check decision precedence.

## Contract

- Reject whitespace-only input as Empty before considering policy. For nonempty input keep the message outside the decision.
- When idle, start immediately unless busy_only is true, in which case return Idle. When busy, follow the requested policy of steering the current run, queuing a follow-up, or rejecting with Busy. busy_only has no further effect.

## Example · interrupt

```rust
assert_eq!(admit("stop", true, true, Policy::Steer), Decision::Steer);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why should validation happen before admission?
