# Gossip & anti-entropy

How do you spread information — membership, config, updates — across thousands of
nodes **without** a central coordinator (a single point of failure and a
bottleneck)? You copy nature: **gossip** (a.k.a. **epidemic**) protocols. Each
node periodically picks a few **random peers** and exchanges state, exactly like a
rumour — or a virus — spreading through a crowd.

**Why it's beautiful:**

- **Fast.** Because every newly-infected node *also* starts spreading, the number
  of informed nodes **roughly doubles each round**, so a rumour reaches all N
  nodes in about **log₂(N)** rounds — ~17 rounds for 100,000 nodes.

```plot
{"title": "Gossip: informed nodes double each round (cluster of 100)", "xLabel": "round", "yLabel": "nodes informed", "xRange": [0, 8], "yRange": [0, 110], "functions": [{"expr": "min(2^x, 100)", "label": "min(2^round, N)", "color": "#16a34a"}]}
```

- **Robust.** No coordinator, no fixed structure; nodes can join, leave, or die
  and the protocol just keeps flowing around the gaps. There's massive redundancy
  (you hear things multiple ways).
- **Scalable & decentralised.** Each node talks to only a few peers per round, so
  per-node load stays constant as the cluster grows.

The cost is **eventual** consistency (it takes a few rounds to converge) and some
**redundant** messages (you'll be told things you already know).

**Anti-entropy** is the reconciliation side of the same coin: peers periodically
compare their data and exchange whatever's missing to **repair divergence** —
often using **Merkle trees** to find the differences cheaply (compare root
hashes, descend only where they differ — the same content-addressing idea from
Git). Dynamo/Cassandra use anti-entropy repair to heal replicas after failures.

Gossip powers real systems: **failure detection** and membership (Cassandra,
Consul's **SWIM**), config/secret propagation, and CRDT dissemination. It's the
go-to when you need **decentralised, failure-tolerant, eventually-consistent**
information spread. You'll simulate the log-N spread next.
