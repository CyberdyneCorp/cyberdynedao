
# Profile hidden Markov models and HMMER

A **profile hidden Markov model (HMM)** is the probabilistic generalisation of a
PSSM. It represents a family with a chain of **match** states (one per consensus
column), plus **insert** and **delete** states that model indels explicitly with
their own transition probabilities — so position-specific gap behaviour is part
of the model, not a fixed penalty.

```mermaid
flowchart LR
  BEGIN["Begin"] --> M1["Match 1"]
  M1 --> M2["Match 2"]
  M1 --> I1["Insert 1"]
  M1 --> D2["Delete 2"]
  M2 --> M3["Match 3"]
  M3 --> END["End"]
```

Three algorithms drive HMMs: **Viterbi** finds the single most likely state path,
the **forward** algorithm sums probability over all paths, and **Baum-Welch**
(an EM method) trains parameters. The **HMMER** package builds profile HMMs
(`hmmbuild`) and searches with them (`hmmsearch`), underpinning the **Pfam**
domain database.

In log space, path probabilities become sums of per-position log terms, so the
model's negative log-likelihood accumulates roughly linearly along a matching
sequence.

```plot
{"title": "HMM negative log-likelihood along a sequence", "xLabel": "position", "yLabel": "accumulated -log P", "xRange": [0, 50], "yRange": [0, 100], "grid": true, "functions": [{"expr": "2*x", "label": "sums per matched column", "color": "#16a34a"}]}
```

Because they pool evidence across an entire family, profile HMMs detect distant
relationships that pairwise BLAST cannot.

**Next:** quantifying conservation with sequence logos.
