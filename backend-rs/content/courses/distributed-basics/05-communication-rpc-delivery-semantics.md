# Communication: RPC & delivery semantics

Nodes cooperate by **passing messages**. The most common pattern is **RPC**
(Remote Procedure Call): make a remote service look like a local function —
`user = userService.get(id)`. Convenient, but the abstraction **leaks**, because
(as we saw) a remote call can fail in ways a local one never does.

**Delivery semantics** — the guarantee about how many times a message/operation is
processed — is the key design choice:

- **At-most-once** — send and don't retry. The operation runs **0 or 1** times.
  Never duplicates, but may be **lost**. Fine for "best-effort" data (a metric
  sample).
- **At-least-once** — retry until acknowledged. The operation runs **1 or more**
  times. Never lost, but may **duplicate** (you retried, but the first attempt had
  actually succeeded — you just didn't hear the ack). The common default.
- **Exactly-once** — runs **precisely once**. The ideal, but **impossible to
  guarantee** at the messaging layer in general. It's *approximated* by combining
  **at-least-once delivery** with **idempotent** processing or **deduplication**.

**Idempotency** is the workhorse that makes retries safe: an operation is
idempotent if doing it twice has the same effect as doing it once. `SET balance =
100` is idempotent; `ADD 50 to balance` is not. The standard trick is an
**idempotency key** (a unique request ID): the receiver records processed IDs and
ignores repeats. This is how payment APIs let you safely retry a charge.

Also know the shape of communication: **synchronous** (caller blocks for the
reply — simple, but couples availability and latency) vs **asynchronous** (fire a
message onto a queue/log and continue — decoupled and resilient, at the cost of
eventual consistency, as in the message-queue lesson). Picking semantics and
sync/async per interaction — and making handlers idempotent — is the daily craft
of building reliable distributed services.
