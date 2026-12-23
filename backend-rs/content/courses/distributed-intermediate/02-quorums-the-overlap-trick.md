# Quorums: the overlap trick

A **quorum** is the minimum number of nodes that must participate in an operation
for it to count. Quorums are how leaderless and replicated systems stay correct
**without** every node agreeing — and the magic is a single property: **any two
quorums overlap.**

With **N** replicas, a write goes to **W** of them and a read consults **R** of
them. If

$$ W + R > N $$

then the read set and the write set are **guaranteed to share at least one
replica** (pigeonhole) — so a read always sees at least one copy of the latest
write. Tag each value with a **version** and the reader picks the highest version
→ **strong reads**, no leader required.

Tuning W and R trades off the three things you care about:

- **Large W** (e.g. W = N) → durable, slow/fragile writes (every replica must be
  up).
- **Large R** → consistent but slow/fragile reads.
- **Small W and R with W + R ≤ N** → fast and highly available, but reads can be
  **stale** (the sets may not overlap).
- **W = R = ⌊N/2⌋ + 1** (majority) → the balanced sweet spot: strong, and
  tolerates ⌊N/2⌋ failures.

This is the same **majority** idea that powers leader election and Raft commits:
two majorities of N always intersect, so the system can never make two
conflicting decisions. Quorums also explain failure tolerance precisely — a write
quorum survives `N − W` down nodes; a read quorum survives `N − R`.

Real systems add wrinkles — **sloppy quorums** and **hinted handoff** (Dynamo)
keep accepting writes on substitute nodes during partitions, trading strict
overlap for availability and reconciling later. You'll simulate how W + R > N
makes reads fresh — and how W + R ≤ N lets them go stale — next.
