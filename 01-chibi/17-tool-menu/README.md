# 17 · Visible tool menu
Chibi · Agent harness · 20–35 minutes

Build the tool list advertised to one model turn.

## What to know in Rust

- **Borrowed collections.** Iterate over slices of string pairs and compare borrowed names.
- **Owned names.** Practice building a qualified `String` with `format!` and collecting results in a `Vec`.
- **Set membership.** Use `HashSet` for membership or deduplication and understand that its iteration order is unspecified.

## Contract

- Each declaration is a namespace and local name. Both are nonempty ASCII identifiers without dots. Render names as namespace.name.
- Keep only enabled namespaces and exclude fully qualified names in the deny list. Comparisons are case sensitive. Keep the first visible occurrence of each qualified name in declaration order.

## Example · filter

```rust
assert_eq!(
    menu(&[("fs", "read"), ("fs", "write")], &["fs"], &["fs.write"]),
    ["fs.read"]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What should happen when two namespaces expose the same local name?
