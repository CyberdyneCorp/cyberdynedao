
# Position-specific scoring and PSI-BLAST

A single substitution matrix treats every column the same, but real families
conserve some positions absolutely and tolerate others freely. A
**position-specific scoring matrix (PSSM)** captures this: it stores a separate
log-odds score for each amino acid *at each column* of an alignment, so conserved
columns reward the right residue strongly and variable columns barely at all.

```mermaid
flowchart LR
  MSA["Seed alignment of homologs"] --> COUNT["Per-column residue counts"]
  COUNT --> PSSM["Position-specific scores"]
  PSSM --> SEARCH["Sensitive database search"]
```

**PSI-BLAST** (Position-Specific Iterated BLAST) automates this: an initial
blastp search collects significant hits, builds a PSSM from their alignment, then
searches again with the PSSM, iterating until convergence. Each round pulls in
more distant homologs that a flat matrix would miss — at the risk of
**profile drift** if unrelated hits contaminate the model.

The payoff is sensitivity to **remote homology**: detection rate climbs with
each iteration but with diminishing returns as the profile saturates.

```plot
{"title": "Remote homologs detected vs PSI-BLAST iterations", "xLabel": "iteration", "yLabel": "fraction of homologs found", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating detection", "color": "#2563eb"}]}
```

PSSMs are the conceptual step from a fixed scoring matrix to the full profile
HMMs that dominate modern family modelling.

**Next:** profile hidden Markov models and HMMER.
