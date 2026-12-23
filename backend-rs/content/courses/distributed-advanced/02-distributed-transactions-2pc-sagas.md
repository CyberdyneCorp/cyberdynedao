# Distributed transactions: 2PC & sagas

A local database gives you **ACID** transactions for free. Across multiple
services or shards, atomicity ("all of these updates happen, or none do") becomes
a hard distributed problem.

**Two-Phase Commit (2PC)** is the classic answer, coordinated by a
**transaction coordinator**:

- **Phase 1 — Prepare.** The coordinator asks every participant: *can you commit?*
  Each does the work tentatively, locks resources, and replies **yes** (vote to
  commit) or **no**.
- **Phase 2 — Commit/Abort.** If **all** voted yes, the coordinator tells everyone
  to **commit**; if **any** said no (or timed out), everyone **aborts**.

It gives atomicity, but it's **blocking and fragile**: participants hold **locks**
between the phases, and if the **coordinator crashes** after participants voted
yes, they're stuck **uncertain** — holding locks, unable to decide — until it
recovers. That latency and unavailability make 2PC a poor fit for high-scale
microservices.

**Sagas** are the scalable alternative. Model a long business transaction as a
**sequence of local transactions**, each in its own service, each with a
**compensating action** that semantically undoes it:

```
Order saga:  create order → reserve stock → charge card → ship
Compensate:  cancel order ← release stock ← refund card ← (n/a)
```

If a step fails, run the **compensations** for the completed steps in reverse.
No global locks, no coordinator holding everyone hostage — but the trade-offs are
real: only **eventual** atomicity, **no isolation** (intermediate states are
visible — an order briefly exists before payment), and **you** must design correct
compensations. Sagas are usually **event/queue-driven** (orchestrated by a central
workflow, or choreographed via events).

The pragmatic guidance from the System Design track holds: **avoid distributed
transactions when you can** — keep data that changes together on one
service/shard, lean on **idempotency** so retries are safe, and when you truly
need a cross-service workflow, prefer a **saga** over 2PC. You'll simulate the 2PC
all-or-nothing decision next.
