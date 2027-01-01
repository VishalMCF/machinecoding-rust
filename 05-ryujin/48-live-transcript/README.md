# 48 · Live transcript reconciliation
Ryūjin · Agent harness · 120–180 minutes

Keep a local transcript consistent while historical pages and live revisions arrive independently.

## What to know in Rust

- **Ordered and sparse collections.** Compare `BTreeMap` iteration order with the lookup behavior of maps and sets used for revision or entry IDs.
- **Entry updates and deletions.** Know how to preserve a first insertion and how to represent a tombstone separately from absent data.
- **Borrowed projections.** Build a result containing `&str` references whose validity is tied to the replica.

## Contract

- new accepts a snapshot revision and a strictly increasing list of (entry ID, text) pairs for its newest page. Each revision after that snapshot contains exactly one operation. live may receive them in arbitrary order. Buffer gaps and apply the longest consecutive sequence. Ignore already applied revisions. For duplicate buffered revisions keep the first. Revision numbers are positive and below u64::MAX.
- Upsert inserts or replaces text and Delete removes an entry. Both take precedence over historical pages even when the ID has never been loaded. A Reset clears visible entries and permanently invalidates the original snapshot pages. Later live changes still apply.
- page merges unordered entries from the original snapshot, possibly overlapping. Return false and do nothing for any other snapshot revision or after an applied Reset. Otherwise return true and fill unseen IDs only. Never resurrect deleted IDs. Snapshot data is internally consistent.
- view returns the latest applied revision and visible entries by ascending ID with borrowed text. Handle sparse IDs and gaps of a billion without allocating for missing numbers. Avoid rescanning history on each live event.

## Example · gap

```rust
let mut r = Replica::new(4, vec![(9, "z".into())]);
r.live(6, Change::Delete(2));
assert!(r.page(4, vec![(2, "old".into())]));
assert_eq!(r.view(), (4, vec![(2, "old"), (9, "z")]));
r.live(5, Change::Upsert(9, "new".into()));
assert_eq!(r.view(), (6, vec![(9, "new")]));
```

## Your task

Implement [the public API](src/lib.rs) using stable Rust 1.85+ and the standard library. Add fields and private helpers as needed. Each instance starts empty unless specified. This exercise runs independently and uses no live services.

Run `cargo test --offline` in this directory. The [acceptance tests](tests/acceptance.rs) initially fail at the unfinished operations. Add two edge cases of your own and explain the runtime and storage costs.

**Review question** — How do pending revisions differ from applied changes when a page arrives?
