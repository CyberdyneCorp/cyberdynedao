# What is a distributed system?

A **distributed system** is a set of independent computers that, to a user, looks
like a single coherent system. They cooperate by passing **messages** over a
network because they share no memory and no clock. Almost everything at scale is
distributed: web backends, databases, file stores, blockchains, even your phone
talking to the cloud.

**Why distribute at all?**

- **Scale** — handle more load/data than one machine can.
- **Availability** — survive the failure of any single machine.
- **Latency** — put data and compute close to users (geo-distribution).
- **Some problems are inherently distributed** — multiple parties, multiple
  locations.

But distribution buys those benefits at the price of **enormous new difficulty**.
The reasons were captured as the **8 fallacies of distributed computing** —
false assumptions that wreck naïve designs:

1. The network is reliable.
2. Latency is zero.
3. Bandwidth is infinite.
4. The network is secure.
5. Topology doesn't change.
6. There is one administrator.
7. Transport cost is zero.
8. The network is homogeneous.

Every one of these is **false**, and every distributed bug can be traced to
trusting one of them. Messages get **lost, delayed, duplicated, or reordered**;
nodes **crash** or — worse — go slow; and parts of the system can't tell the
difference between "the other node is down" and "the network between us is
broken."

The mental shift for this whole track: **stop thinking of remote calls as
function calls.** A local call always returns; a remote call may never return,
may return late, or may have executed *without you ever hearing back*. Designing
for that uncertainty is what distributed systems is about.
