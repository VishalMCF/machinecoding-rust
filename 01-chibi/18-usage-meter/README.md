# 18 · Token meter
Chibi · Agent harness · 20–35 minutes

Compute the bill for a model response using integer prices.

## What to know in Rust

- **Integer types and casts.** Widen each operand before multiplying and know that an `as` cast after multiplication cannot prevent overflow.
- **Validation and `Option`.** Return `None` for an invalid count before computing a bill.
- **Boundary tests.** Use typed numeric literals and constants such as `u32::MAX`.

## Contract

- The input count includes cache hits. Rates are integer microcredits per token in the order uncached input, cached input, output.
- Return None if hits exceed input. Otherwise return the exact total including output. Counts and rates are u32 and multiplication must never wrap.

## Example · mixed

```rust
assert_eq!(charge(10, 4, 2, [3, 1, 5]), Some(32));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why can two valid products overflow their original integer type?
