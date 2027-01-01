# 07 · Atomic edit batch
Kenshi · Technique · 55–85 minutes

Apply a batch of replacements against one immutable file snapshot.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## What to know in Rust

- **UTF-8 ranges.** Practice finding byte offsets at character boundaries and representing spans with `Range<usize>`.
- **Matching and overlap.** Know that `match_indices` yields disjoint matches, and understand why checking overlapping occurrences needs care.
- **Fallible processing.** Use a custom error enum and `Result` to report validation errors before producing an owned string.

## Contract

- Each pair is (needle, replacement). Validate in request order. Return Empty, Missing or Repeated with the zero-based index of the first invalid needle. Count overlapping matches too.
- After all needles validate, reject intersecting source ranges with Overlap. Adjacent ranges are legal. Replacement text may be empty or introduce new matches.
- Return the entire resulting UTF-8 file or a single error. Never expose a partial edit. Preserve line endings. Build the output in one pass after validation.

## Example · snapshot

```rust
assert_eq!(edit("ab", &[("b","a"),("a","ππ")]), Ok("ππa".into()));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. How do you keep offsets valid when replacement lengths differ?
