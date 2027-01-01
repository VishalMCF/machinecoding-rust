# Path of the Sword
**Five ranks · One journey**

Practice Rust by rebuilding small parts of a terminal coding agent. Each directory two levels down is a complete exercise. Pick any one, even if you have skipped the previous ranks. All data is synthetic. No API keys, network, Pi checkout or external crates are required.

## First session

With Rust 1.85+ and Cargo, run these from the repository root.

```sh
cargo test --offline -p kill-ring
# Implement the public API in 01-chibi/01-kill-ring/src/lib.rs
cargo test --offline -p kill-ring
cargo fmt --all -- --check
```

The first run fails at the unfinished methods. Keep the public signatures, add private fields and helpers freely, and add at least two cases beyond the provided tests. Explain the invariant you rely on and the time and memory cost of each operation. For later ranks, walk through a failure and recovery sequence before coding.

Use `cargo check --workspace --tests --offline` to check every interface without running unfinished exercises. Each crate also works copied out on its own. Time ranges below are per exercise.

## 01 · Chibi · The Curious Warrior

**Initiation** · 20–35 minutes each

- [01 · Editor kill ring](01-chibi/01-kill-ring/) — Let an editor recover deleted text and cycle through earlier deletions.
- [02 · Prompt slots](01-chibi/02-prompt-slots/) — Expand positional arguments inside reusable prompts.
- [03 · Tool output window](01-chibi/03-output-window/) — Show as many complete output lines as a byte budget permits.

## 02 · Mokuken · The Wooden Blade

**Foundation** · 35–55 minutes each

- [04 · Model picker](02-mokuken/04-model-picker/) — Resolve a shorthand model request against an ordered provider catalog.
- [05 · Turn inbox](02-mokuken/05-turn-inbox/) — Deliver steering messages before queued follow-ups at safe turn boundaries.
- [06 · Event hub](02-mokuken/06-event-hub/) — Route a published event to matching listener IDs in registration order.

## 03 · Kenshi · The Disciplined Duelist

**Technique** · 55–85 minutes each

- [07 · Atomic edit batch](03-kenshi/07-atomic-edit/) — Apply a batch of replacements against one immutable file snapshot.
- [08 · Session tree](03-kenshi/08-session-tree/) — Switch between conversation branches without copying prior messages.
- [09 · Bracketed paste decoder](03-kenshi/09-paste-decoder/) — Recognize terminal paste frames even when their delimiters cross input chunks.

## 04 · Meijin · The Blade Master

**Mastery** · 85–120 minutes each

- [10 · File mutation scheduler](04-meijin/10-mutation-queue/) — Schedule concurrent writes without letting a later request overtake a conflicting waiter.
- [11 · Context compaction planner](04-meijin/11-context-cut/) — Fit a conversation into a model window while keeping complete recent turns.
- [12 · Retry clock](04-meijin/12-retry-clock/) — Drive one provider request through retries using a virtual clock.

## 05 · Ryūjin · The Dragon Spirit

**Legend** · 120–180 minutes each

- [13 · Parallel tool batch](05-ryujin/13-tool-batch/) — Coordinate parallel tools and exclusive calls while publishing results in request order.
- [14 · Crash-safe session journal](05-ryujin/14-session-journal/) — Recover committed key-value updates from a log interrupted at any byte.
- [15 · Bounded agent stream](05-ryujin/15-agent-stream/) — Build a thread-safe event stream with backpressure, a final result and cancellation.

## Explore Pi

[Trace the modules behind these exercises](PI-MAP.md). The local briefs define all required behavior.
