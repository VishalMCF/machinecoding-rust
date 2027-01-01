# How Pi fits together

These exercises isolate decisions from [Pi at 3ae0194a72](https://github.com/earendil-works/pi/tree/3ae0194a72/packages). The contracts simplify Pi's behavior for offline practice. Follow the source links after an attempt to compare tradeoffs.

1. **Input.** The terminal receives fragments. Its input buffer recognizes complete sequences, while the editor keeps deleted text for later reuse. Prompt templates turn arguments into instructions.
2. **Routing.** The coding agent resolves model references against a catalog. The agent loop decides when queued user messages enter the conversation and streams provider output to listeners.
3. **Tools.** One model response can request several calls. Scheduling determines which may run together. File mutations must respect overlapping paths, edits need unambiguous targets, and large results must fit a display budget.
4. **Continuity.** A session stores parent-linked entries. The selected branch determines the visible conversation. Compaction reduces older context while preserving useful recent turns. Retry state controls when another attempt can run.

## Source map

| Exercise | Pi module | Design question |
|---|---|---|
| [Editor kill ring](01-chibi/01-kill-ring/) | [tui/src/kill-ring](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/tui/src/kill-ring.ts) | What stays valid when a borrowed entry is visible? |
| [Prompt slots](01-chibi/02-prompt-slots/) | [coding-agent/src/core/prompt-templates](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/prompt-templates.ts) | How do you avoid rescanning an argument that contains another slot? |
| [Tool output window](01-chibi/03-output-window/) | [coding-agent/src/core/tools/truncate](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/tools/truncate.ts) | Why can an empty visible string have several possible omission counts? |
| [Model picker](02-mokuken/04-model-picker/) | [coding-agent/src/core/model-resolver](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/model-resolver.ts) | When can a preference change the winner? |
| [Turn inbox](02-mokuken/05-turn-inbox/) | [agent/src/agent](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/agent/src/agent.ts) | Can continuous steering starve a follow-up? |
| [Event hub](02-mokuken/06-event-hub/) | [coding-agent/src/core/event-bus](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/event-bus.ts) | How would you preserve ordering if exact and wildcard listeners lived in separate indexes? |
| [Atomic edit batch](03-kenshi/07-atomic-edit/) | [coding-agent/src/core/tools/edit-diff](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/tools/edit-diff.ts) | How do you keep offsets valid when replacement lengths differ? |
| [Session tree](03-kenshi/08-session-tree/) | [coding-agent/src/core/session-manager](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/session-manager.ts) | How much storage does adding a sibling require? |
| [Bracketed paste decoder](03-kenshi/09-paste-decoder/) | [tui/src/stdin-buffer](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/tui/src/stdin-buffer.ts) | How can you test that every chunk partition yields the same events? |
| [File mutation scheduler](04-meijin/10-mutation-queue/) | [coding-agent/src/core/tools/file-mutation-queue](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/tools/file-mutation-queue.ts) | What prevents two overlapping requests from waiting on each other? |
| [Context compaction planner](04-meijin/11-context-cut/) | [coding-agent/src/core/compaction/compaction](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/compaction/compaction.ts) | Can the first legal cut increase total cost? |
| [Retry clock](04-meijin/12-retry-clock/) | [coding-agent/src/core/agent-session](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/coding-agent/src/core/agent-session.ts) | Which state prevents a late reply from consuming retry budget? |
| [Parallel tool batch](05-ryujin/13-tool-batch/) | [agent/src/agent-loop](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/agent/src/agent-loop.ts) | How do you separate admission order from publication order? |
| [Crash-safe session journal](05-ryujin/14-session-journal/) | [durable/src/storage/jsonl/storage](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/durable/src/storage/jsonl/storage.ts) | Why can a complete frame still be unsafe as an append boundary? |
| [Bounded agent stream](05-ryujin/15-agent-stream/) | [ai/src/utils/event-stream](https://github.com/earendil-works/pi/blob/3ae0194a72/packages/ai/src/utils/event-stream.ts) | Which state changes must be visible before a waiter wakes? |
