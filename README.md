# Path of the Sword
**Five ranks · One journey**

**50 independent Rust problems · 10 per rank · 35 focused on building an agent harness**

An agent harness runs a model, dispatches its tool requests, and keeps conversations consistent across failures. The harness exercises use simulated providers, tools, storage, and clocks. No terminal interface is required.

Each rank starts with three original exercises. IDs 16–50 form the harness track, grouped by difficulty. IDs are stable so the original exercise paths still work. Each directory two levels down is a complete exercise. Pick any one, even if you have skipped the previous ranks. All data is synthetic. No API keys, network, Pi checkout or external crates are required.

## A route through the harness

Follow one request across five exercises. Each one has its own API and data, so you can start at any step.

1. [16 · Submission gate](01-chibi/16-input-gate/) decides whether a request starts or waits.
2. [26 · Idempotent submissions](02-mokuken/26-submission-book/) handles retries from the same client.
3. [30 · Scripted agent loop](03-kenshi/30-scripted-loop/) runs a model, invokes tools and builds a transcript.
4. [43 · Committed tool outbox](04-meijin/43-tool-outbox/) recovers calls that still need a result.
5. [50 · Durable agent harness](05-ryujin/50-durable-harness/) brings those concerns together in a restartable runtime.

To practice the loop directly, run `cargo test --offline -p scripted-loop` and open the linked brief for problem 30.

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

**Agent harness**

- [16 · Submission gate](01-chibi/16-input-gate/) — Decide how a conversation should handle a new user message.
- [17 · Visible tool menu](01-chibi/17-tool-menu/) — Build the tool list advertised to one model turn.
- [18 · Token meter](01-chibi/18-usage-meter/) — Compute the bill for a model response using integer prices.
- [19 · Active conversation window](01-chibi/19-reset-window/) — Choose the messages visible to the next model call after a reset.
- [20 · Turn stop decision](01-chibi/20-turn-stop/) — Choose the next action after a provider returns a response.
- [21 · Agent settings](01-chibi/21-agent-options/) — Resolve generation settings for a single conversation.
- [22 · Run summary](01-chibi/22-run-summary/) — Summarize the work completed during the most recent agent run.

## 02 · Mokuken · The Wooden Blade

**Foundation** · 35–55 minutes each

- [04 · Model picker](02-mokuken/04-model-picker/) — Resolve a shorthand model request against an ordered provider catalog.
- [05 · Turn inbox](02-mokuken/05-turn-inbox/) — Deliver steering messages before queued follow-ups at safe turn boundaries.
- [06 · Event hub](02-mokuken/06-event-hub/) — Route a published event to matching listener IDs in registration order.

**Agent harness**

- [23 · System prompt ledger](02-mokuken/23-prompt-ledger/) — Replay changes to named system prompt sections across turns.
- [24 · Provider session reuse](02-mokuken/24-provider-pool/) — Reuse provider connections until the conversation switches models.
- [25 · Tool result matching](02-mokuken/25-call-match/) — Pair unordered tool responses with their original requests.
- [26 · Idempotent submissions](02-mokuken/26-submission-book/) — Prevent a retried client request from starting another agent run.
- [27 · Partial response buffer](02-mokuken/27-delta-buffer/) — Batch streamed text into updates before committing it to a conversation.
- [28 · Transcript paging](02-mokuken/28-history-page/) — Load older transcript entries while new messages arrive.
- [29 · Submission hooks](02-mokuken/29-hook-chain/) — Run extension hooks in order before committing a user message.

## 03 · Kenshi · The Disciplined Duelist

**Technique** · 55–85 minutes each

- [07 · Atomic edit batch](03-kenshi/07-atomic-edit/) — Apply a batch of replacements against one immutable file snapshot.
- [08 · Session tree](03-kenshi/08-session-tree/) — Switch between conversation branches without copying prior messages.
- [09 · Bracketed paste decoder](03-kenshi/09-paste-decoder/) — Recognize terminal paste frames even when their delimiters cross input chunks.

**Agent harness**

- [30 · Scripted agent loop](03-kenshi/30-scripted-loop/) — Run an agent against a deterministic sequence of model replies and local tool functions.
- [31 · Atomic registry reload](03-kenshi/31-tool-registry/) — Replace a live extension registry without changing tools already captured by a turn.
- [32 · Parked tool approvals](03-kenshi/32-approval-desk/) — Suspend sensitive calls until the user responds or the deadline passes.
- [33 · Concurrent spend reservations](03-kenshi/33-spend-guard/) — Reserve a shared conversation budget before dispatching parallel model calls.
- [34 · Fair conversation dispatcher](03-kenshi/34-fair-runs/) — Share a worker pool across active conversations without running two jobs from one conversation at once.
- [35 · Conversation forks](03-kenshi/35-context-fork/) — Branch a transcript at a historical entry and let each branch grow independently.
- [36 · Committed change feed](03-kenshi/36-watch-feed/) — Serve reconnecting observers from a bounded history of committed conversation changes.

## 04 · Meijin · The Blade Master

**Mastery** · 85–120 minutes each

- [10 · File mutation scheduler](04-meijin/10-mutation-queue/) — Schedule concurrent writes without letting a later request overtake a conflicting waiter.
- [11 · Context compaction planner](04-meijin/11-context-cut/) — Fit a conversation into a model window while keeping complete recent turns.
- [12 · Retry clock](04-meijin/12-retry-clock/) — Drive one provider request through retries using a virtual clock.

**Agent harness**

- [37 · Atomic turn commits](04-meijin/37-commit-batch/) — Commit transcript entries and document changes together under optimistic revision checks.
- [38 · Checkpoint migration](04-meijin/38-task-upgrade/) — Upgrade persisted agent tasks when a registry changes versions.
- [39 · Child task joins](04-meijin/39-child-join/) — Resume a parent when enough child tasks return successfully.
- [40 · Stream fragment reassembly](04-meijin/40-stream-repair/) — Reassemble out-of-order provider fragments and detect inconsistent retransmissions.
- [41 · Background compaction](04-meijin/41-compaction-race/) — Install a summary only if the transcript prefix it represents is still valid.
- [42 · Worker leases](04-meijin/42-task-leases/) — Prevent stale workers from publishing results after a reassignment.
- [43 · Committed tool outbox](04-meijin/43-tool-outbox/) — Deliver committed tool calls to a worker and recover unacknowledged calls after a restart.

## 05 · Ryūjin · The Dragon Spirit

**Legend** · 120–180 minutes each

- [13 · Parallel tool batch](05-ryujin/13-tool-batch/) — Coordinate parallel tools and exclusive calls while publishing results in request order.
- [14 · Crash-safe session journal](05-ryujin/14-session-journal/) — Recover committed key-value updates from a log interrupted at any byte.
- [15 · Bounded agent stream](05-ryujin/15-agent-stream/) — Build a thread-safe event stream with backpressure, a final result and cancellation.

**Agent harness**

- [44 · Structured subagent cancellation](05-ryujin/44-abort-tree/) — Coordinate cancellation across a changing tree of foreground and detached agent tasks.
- [45 · Dependency-aware tool runner](05-ryujin/45-dependency-runner/) — Execute a graph of dependent tool calls with bounded parallelism and deterministic failure propagation.
- [46 · Crash-aware generation replay](05-ryujin/46-checkpoint-replay/) — Recover a model turn from its durable event history without trusting volatile progress.
- [47 · Serializable conversation transactions](05-ryujin/47-versioned-session/) — Let concurrent agent tasks edit shared conversation documents with optimistic conflict detection.
- [48 · Live transcript reconciliation](05-ryujin/48-live-transcript/) — Keep a local transcript consistent while historical pages and live revisions arrive independently.
- [49 · Virtual-time harness simulator](05-ryujin/49-harness-simulator/) — Build a deterministic test harness that reproduces races between model completions, timeouts and cancellation.
- [50 · Durable agent harness](05-ryujin/50-durable-harness/) — Build a restartable single-conversation runtime that coordinates user input, model turns, parallel tools and cancellation.

## Explore Pi

[Trace the modules behind these exercises](PI-MAP.md). The local briefs define all required behavior.
