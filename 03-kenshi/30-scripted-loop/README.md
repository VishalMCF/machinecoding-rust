# 30 · Scripted agent loop
Kenshi · Agent harness · 55–85 minutes

Run an agent against a deterministic sequence of model replies and local tool functions.

## What to know in Rust

- **Exhaustive reply handling.** Match enum variants by reference so you can read the script without consuming it.
- **Function-pointer tables.** Find a named entry and call its `fn(&str) -> String` handler.
- **Owned transcript data.** Know which values can move into log entries and which borrowed inputs need an owned copy.

## Contract

- Begin the transcript with the user text. Consume one reply per turn up to the given limit. Answer appends its text and stops successfully. Call appends the tool name and argument as one Call entry, then appends its Result before the next turn.
- Look up the first exact tool name in the supplied table and invoke it once with the argument. A missing tool produces the literal result unknown tool and the loop continues. No real tools are needed.
- If another reply is needed, check the turn limit before checking script exhaustion. Return the entire transcript with Answered, Limit or Exhausted. Never consume trailing replies after an answer.

## Example · round trip

```rust
let script = [
    Reply::Call("up".into(), "hi".into()),
    Reply::Answer("ok".into()),
];
let (log, end) = run("go", &script, &[("up", str::to_uppercase)], 2);
assert_eq!(end, End::Answered);
assert_eq!(
    log,
    [
        Entry::User("go".into()),
        Entry::Call("up".into(), "hi".into()),
        Entry::Result("HI".into()),
        Entry::Answer("ok".into())
    ]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Where would you place a checkpoint to avoid rerunning a completed tool?
