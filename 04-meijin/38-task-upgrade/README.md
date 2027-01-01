# 38 · Checkpoint migration
Meijin · Agent harness · 85–120 minutes

Upgrade persisted agent tasks when a registry changes versions.

## What to know in Rust

- **Composite-key lookup.** Index migration steps by kind and source version while understanding which references may safely borrow from the registry.
- **Optional function results.** Read `fn(&str) -> Option<String>` and move each successful transformation into the next step.
- **Version boundaries.** Know when a `u32` increment is safe and how matching can distinguish a missing step from an unsupported version.

## Contract

- The registry is a slice of unique task kinds and current u32 versions. Each task carries a kind, version and payload. Process tasks independently in input order. Unknown kinds yield Missing and newer stored versions yield TooNew.
- To reach the current version apply consecutive steps keyed by kind and source version. Each successful function transforms the payload and advances one version. A missing step or a function returning None yields Blocked at the source version. Never return partially upgraded data.
- Return Ready with the current version and final text for each successful task. An already current task needs no step. Step keys are unique. Index rules once and avoid rescanning the registry per step.

## Example · chain

```rust
let t = Task {
    kind: "a".into(),
    version: 1,
    payload: "x".into(),
};
assert_eq!(
    upgrade(
        &[t],
        &[("a", 3)],
        &[
            ("a", 2, |s| Some(format!("{s}2"))),
            ("a", 1, |s| Some(format!("{s}1")))
        ]
    ),
    [Status::Ready(3, "x12".into())]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What must survive a migration failure to allow a later retry?
