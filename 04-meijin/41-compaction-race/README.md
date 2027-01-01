# 41 · Background compaction
Meijin · Agent harness · 85–120 minutes

Install a summary only if the transcript prefix it represents is still valid.

## What to know in Rust

- **Snapshot ownership.** Understand how cloning a slice into owned strings frees the caller to mutate the original state afterward.
- **Splicing and borrowed views.** Practice `Vec::splice` or splitting a vector and consider the cost of moving its suffix.
- **IDs and invalidation.** Represent ticket metadata independently of the text it describes and practice clearing that metadata in bulk.

## Contract

- A conversation holds a list of strings. append extends it. begin(count) captures the first count items for a background summarizer and returns a unique increasing ticket starting at 1 with a copy of that prefix. Reject zero or out-of-range lengths without consuming a ticket.
- finish(ticket, summary) atomically replaces that prefix with one summary item while preserving all later entries, including new appends. Reject unknown tickets. The first successful finish invalidates every earlier or concurrent outstanding ticket.
- reset clears history and invalidates outstanding tickets even if the same text is later restored. IDs never repeat or overflow. view borrows current entries. Keep constant metadata per ticket and avoid retaining extra text after returning a capture.

## Example · append during

```rust
let mut c = Context::default();
c.append("a".into());
c.append("b".into());
assert_eq!(c.begin(2), Some((1, vec!["a".into(), "b".into()])));
c.append("c".into());
assert!(c.finish(1, "ab".into()));
assert_eq!(c.view(), ["ab", "c"]);
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — Why is comparing text insufficient to detect a reset?
