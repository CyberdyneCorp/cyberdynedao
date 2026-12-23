# The consensus problem

Again and again, distributed systems need a set of nodes to **agree on a single
value** despite failures and message loss: *who is the leader? what's the next
entry in the log? did this transaction commit?* This is **consensus**, and it is
*the* central problem of the field.

Formally, a consensus protocol must guarantee:

- **Agreement** — all non-faulty nodes decide the **same** value.
- **Validity** — the value decided was actually **proposed** by some node (no
  values invented from thin air).
- **Termination** — all non-faulty nodes **eventually decide** (it doesn't hang
  forever).

Sounds simple; it is brutally hard, because of a foundational result — the **FLP
impossibility theorem**: in a fully **asynchronous** system (no bound on message
delay) where even **one** node may crash, **no** consensus protocol can guarantee
*all three* properties. You can't have safety *and* guaranteed termination when
you can't tell a slow node from a dead one.

So real protocols make a pragmatic escape: they keep **safety always** (never
decide two different values) and achieve **termination "eventually," assuming
partial synchrony** (the network behaves *most* of the time) — typically using
**timeouts** to make progress and a **majority quorum** to stay correct.

The famous practical protocols:

- **Paxos** — the original, correct, and notoriously hard to understand.
- **Raft** — designed for **understandability**: a single elected **leader**
  replicates an append-only **log** to followers; a **majority** must acknowledge
  before an entry is committed. Now the default in real systems (etcd, Consul,
  CockroachDB…).

The reliance on a **majority (quorum)** is the thread tying this together: any two
majorities of N nodes **overlap**, so they can't independently decide conflicting
things — which is why a 5-node cluster survives 2 failures but a partition with
only 2 reachable nodes **can't elect a leader** (no majority). The next course
turns these ideas — quorums, leader election, vector clocks, gossip — into running
simulations.
