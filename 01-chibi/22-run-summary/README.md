# 22 · Run summary
Chibi · Agent harness · 20–35 minutes

Summarize the work completed during the most recent agent run.

## Contract

- Select the last Begin and scan until the first End after it or the end of input. Ignore events outside this interval. Return None if there is no Begin.
- Return the number of model attempts, successful tools, failed tools and whether the run ended. Tool(true) denotes success. A newer Begin supersedes any unfinished run.

## Example · complete

```rust
use Event::*;
assert_eq!(
    summary(&[Begin, Attempt, Tool(true), Tool(false), End, Attempt]),
    Some((1, 1, 1, true))
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why would counting the entire conversation be misleading?
