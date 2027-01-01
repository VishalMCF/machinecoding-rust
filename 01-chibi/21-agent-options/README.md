# 21 · Agent settings
Chibi · Agent harness · 20–35 minutes

Resolve generation settings for a single conversation.

## What to know in Rust

- **Optional fields.** Distinguish `None` from explicit values such as `Some(false)`.
- **Access through borrowing.** Use `Option::as_deref` when you need an `Option<&str>` from an `Option<String>`.
- **Owned result construction.** Practice replacing individual tuple or struct fields while keeping valid earlier values.

## Contract

- Each layer contains optional model name, token limit and streaming flag. Read layers from lowest to highest priority. Start with model local, limit 1024 and streaming enabled.
- Override each field independently. Ignore blank names and zero limits. Trim surrounding whitespace on names. An explicit false is meaningful.

## Example · override one

```rust
let layer = Layer {
    model: Some(" fast ".into()),
    limit: None,
    stream: Some(false),
};
assert_eq!(resolve(&[layer]), ("fast".into(), 1024, false));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How does an omitted setting differ from disabling it?
