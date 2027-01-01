# 29 · Submission hooks
Mokuken · Agent harness · 35–55 minutes

Run extension hooks in order before committing a user message.

## What to know in Rust

- **Function pointers.** Read `fn(&str) -> Change` and know when a noncapturing closure coerces to that type.
- **Borrowing between calls.** Pass text by reference and account for ownership when a hook returns replacement text.
- **Indexed errors.** Use `enumerate`, `Result`, and early return to attach the failing hook's position.

## Contract

- Each hook receives the current text and returns Keep, Replace with new text, or Reject with a reason. Replacements become visible to subsequent hooks immediately.
- On rejection stop without invoking later hooks and return Err with the zero-based hook index and reason. Otherwise return the final text. An empty replacement is valid. Hooks are function pointers.

## Example · pipeline

```rust
assert_eq!(
    apply(
        "a",
        &[
            |s| Change::Replace(s.to_uppercase()),
            |s| Change::Replace(format!("{s}!"))
        ]
    ),
    Ok("A!".into())
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — What changes if a hook mutates external state before a later rejection?
