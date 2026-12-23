
# Maximum parsimony and homoplasy

**Maximum parsimony (MP)** scores a tree by the *minimum number of character
changes* it requires; the best tree needs the fewest changes (Occam's razor).
Given a topology and the tip states, the **Fitch algorithm** computes the minimum
changes for a binary/multistate character in one post-order pass: take the
intersection of children's state sets if non-empty, else the union (adding one
step).

The catch is **homoplasy** — similarity not due to shared ancestry: convergence,
parallelism and reversal. Homoplasy inflates the apparent number of changes and
can actively *mislead* MP. The notorious failure is **long-branch attraction
(LBA)**: two unrelated long branches accumulate independent changes that, by
chance, match, and parsimony groups them together.

```mermaid
flowchart TB
  T["Candidate topology + tip states"] --> FITCH["Fitch pass (post-order)"]
  FITCH --> LEN["Tree length = total steps"]
  LEN --> SEARCH["Search topologies for minimum length"]
  SEARCH --> MPT["Most-parsimonious tree(s)"]
```

The **consistency index** $CI = m/s$ (minimum possible steps over observed steps)
and **retention index** quantify how much homoplasy a dataset carries. MP is fast
and assumption-light but statistically **inconsistent** under LBA conditions —
motivating explicit probabilistic models.

**Next:** modelling substitution as a Markov process.
