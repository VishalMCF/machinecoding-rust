# 50 · Durable agent harness
Ryūjin · Agent harness · 120–180 minutes

Build a restartable single-conversation runtime that coordinates user input, model turns, parallel tools and cancellation.

## What to know in Rust

- **State machines with owned data.** Model queued requests, outstanding model turns, and tool batches with enums and exhaustive matches.
- **Snapshot ownership.** Know how to create an independently owned checkpoint and move it back into a runtime on restore.
- **Composite callback identity.** Represent request, turn, and tool index together and use optional result slots for pending versus completed calls.
- **Replay testing.** Compare logs from two runtimes using `PartialEq` and distinguish committed records from emitted actions.

## Contract

- new takes a positive maximum number of model turns per request. submit accepts a globally fresh request ID and user text. Reject duplicate submissions silently. Run one request at a time in FIFO order. When a request starts, append User(id,text) to the committed log and emit Model(id,1). Queueing a request produces no log entry until it starts.
- model accepts only the active request and its outstanding one-based turn number. Answer appends Answer(id,text) and completes the request. Calls contains one or more tool names. Append Calls(id,turn,names) and emit Tool(id,turn,index,name) in list order using zero-based indices. Duplicate names are distinct calls.
- tool accepts the first result per outstanding index for that request and turn. Save it immediately, without publishing any results until the whole batch finishes. Then append Result(id,turn,index,text) for every call in index order. If the turn limit is reached append Limited(id) and finish. Otherwise emit Model(id,next turn). Answers on the last turn are allowed.
- cancel removes a queued request silently or appends Cancelled(id) for the active request, discarding any unpublished batch results. A cancelled ID stays used. Ignore unknown, stale, duplicate and out-of-phase callbacks. Every completion or active cancellation immediately starts the next queued request in the same operation.
- checkpoint captures all durable state in an owned value independent of future mutations. restore consumes that value and returns a runtime plus only the outstanding model action or missing tool actions in index order, with unchanged IDs. An idle restore emits nothing. Restoring must never duplicate committed entries. Treat each public operation as atomic. No actual storage or provider is required.
- log borrows committed entries in order. Keep normal event processing independent of historical log length. Add a test comparing uninterrupted execution with restoration after each event, allowing only the specified reissued actions. Document how a tool could deduplicate a repeated delivery.

## Example · partial recovery

```rust
use Action::*;
let mut h = Harness::new(2);
assert_eq!(h.submit(7, "go".into()), [Model(7, 1)]);
let names = vec!["a".into(), "b".into()];
assert_eq!(
    h.model(7, 1, Reply::Calls(names.clone())),
    [Tool(7, 1, 0, "a".into()), Tool(7, 1, 1, "b".into())]
);
assert!(h.tool(7, 1, 1, "B".into()).is_empty());
let (mut h, actions) = Harness::restore(h.checkpoint());
assert_eq!(actions, [Tool(7, 1, 0, "a".into())]);
assert_eq!(h.tool(7, 1, 0, "A".into()), [Model(7, 2)]);
assert_eq!(
    h.log(),
    [
        Entry::User(7, "go".into()),
        Entry::Calls(7, 1, names),
        Entry::Result(7, 1, 0, "A".into()),
        Entry::Result(7, 1, 1, "B".into())
    ]
);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Which pieces of state must be saved together to prevent a lost or duplicated tool result?
