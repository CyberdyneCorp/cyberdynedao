# What is a blockchain?

A blockchain is a **distributed ledger** — a database that many computers keep
a copy of, where everyone agrees on the same history without trusting a central
authority. A useful mental model is a very particular database:

- **fast to read**, but **slow to write** — every write needs the network to
  reach *consensus* first;
- **append-only** — you add new records, you don't edit old ones;
- **every write costs money** (a "gas" fee), so you store small things
  (amounts, hashes, short strings), not files.

## The problem it solves: double-spending

Digital money is just data — and data can be copied. What stops Alice paying
the same coin to two people?

```mermaid
flowchart TD
  A[Alice has 1 coin] --> B[pays Bob]
  A --> C[copies it]
  C --> D[pays Carol the same coin]
  B --> G[Double spend!]
  D --> G
  G --> H[Bank: a trusted middleman decides]
  G --> I[Blockchain: shared ledger + consensus]
```

A bank solves this by being a trusted middleman. A blockchain solves it by
making **everyone** hold the ledger and agree, via math, on which transaction
came first — no middleman required.

## A chain of blocks

Transactions are grouped into **blocks**, and each block points back to the one
before it, forming a chain:

```mermaid
flowchart LR
  G([Genesis]) --> B1[Block 1] --> B2[Block 2] --> B3[Block N...]
```

**Next:** the cryptographic glue that makes this chain tamper-evident — hashing.
