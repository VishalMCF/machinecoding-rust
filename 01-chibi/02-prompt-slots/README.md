# 02 · Prompt slots
Chibi · Initiation · 20–35 minutes

Expand positional arguments inside reusable prompts.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **UTF-8 and indexing.** Know the difference between bytes and characters, and when a byte offset can slice a `str` safely.
- **Fallible conversion.** Practice parsing ASCII digits with `str::parse` and reading a slice with `get`. Both let you handle invalid or missing indices explicitly.
- **String construction.** Use `String::push_str` to append borrowed text and `join` to combine arguments.

## Contract

- Scan left to right. $$ emits one dollar, $* joins all arguments with one space, and $ followed by ASCII digits consumes the longest digit run as a one-based index.
- Leading zeros are allowed. Zero, overflow and missing arguments expand to empty text. Preserve every other character including stray dollars.
- Never expand inserted text again. Support UTF-8 and arbitrarily long digit runs.

## Example · review prompt

```rust
assert_eq!(expand("review $2 in $1", &["lib", "diff"]), "review diff in lib");
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. How do you avoid rescanning an argument that contains another slot?
