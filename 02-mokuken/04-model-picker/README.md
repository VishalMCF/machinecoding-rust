# 04 · Model picker
Mokuken · Foundation · 35–55 minutes

Resolve a shorthand model request against an ordered provider catalog.

Implement the API in [src/lib.rs](src/lib.rs) with stable Rust 1.85+ and the standard library. Keep state local to each instance or call. Run `cargo test --offline` here. The starter compiles and the unfinished operations panic.

## Contract

- Catalog entries are unique provider/id pairs of nonempty lowercase ASCII names without slashes. Ignore disabled providers. Queries are case sensitive.
- A query with a slash requires an exact full pair. Otherwise try exact id first, then id prefix. Empty query or no matches gives Missing.
- Use only the best matching tier. If any candidates there have the preferred provider, keep only those. Return One with original catalog index or Ambiguous with all remaining indices in catalog order.

## Example · exact wins

```rust
assert_eq!(pick(&[("a","pro"),("b","pro-max")], "pro", Some("b"), &[]), Pick::One(0));
```

## Review

Pass [the acceptance suite](tests/acceptance.rs), add two boundary tests and explain the cost of your approach. When can a preference change the winner?
