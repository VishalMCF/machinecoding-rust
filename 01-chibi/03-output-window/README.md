# 03 · Tool output window
Chibi · Initiation · 20–35 minutes

Show as many complete output lines as a byte budget permits.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **Slices and iterators.** Practice walking a slice forward or backward and keeping track of how many elements you select.
- **Byte counts.** `str::len` measures UTF-8 bytes. Include delimiter bytes when reasoning about a limit.
- **Borrowed input and owned output.** Understand `&[&str]` and how `join` produces a new `String`.

## Contract

- Input lines contain no LF. Choose the longest contiguous prefix (Head) or suffix (Tail) satisfying both limits. Preserve input order. Never skip a blocking line.
- Join selected lines with a single LF between neighbors. Count UTF-8 bytes including separators. Empty lines count as lines.
- Return the joined string and number of omitted lines. Zero lines always fit. Avoid building strings for rejected candidates.

## Example · byte boundary

```rust
assert_eq!(window(&["π","a","zz"], Side::Head, 3, 4), ("π\na".into(),1));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. Why can an empty visible string have several possible omission counts?
