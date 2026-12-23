
# Stochastic gene expression

When molecules are present in small numbers — a handful of mRNAs, one or two
copies of a gene — reactions are inherently **random**. Deterministic ODEs give
average behaviour but miss the cell-to-cell variability (**noise**) that this
discreteness produces. The correct description is the **chemical master
equation**, usually simulated with the **Gillespie stochastic simulation
algorithm (SSA)**, which draws random reaction times and identities exactly.

Noise is split into **intrinsic** (randomness of the gene's own reactions,
measured with a two-reporter assay) and **extrinsic** (fluctuations in shared
factors like polymerase). For a simple birth–death process the steady-state copy
number follows a **Poisson** distribution, so the **Fano factor** (variance/mean)
is 1; bursty transcription pushes it above 1.

```mermaid
flowchart LR
  GENE["Gene"] -->|bursty| MRNA["mRNA"]
  MRNA --> PROT["Protein"]
  MRNA -->|degrade| NULL["∅"]
  PROT -->|degrade| NULL
```

For a Poisson copy-number distribution the relative noise (CV) falls as
$1/\sqrt{\langle n \rangle}$ — fewer molecules, more noise:

```plot
{"title": "Poisson noise: CV = 1/sqrt(mean copy number)", "xLabel": "mean copy number", "yLabel": "coefficient of variation", "xRange": [1, 50], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "CV", "color": "#2563eb"}]}
```

**Next:** modelling metabolism without knowing every rate constant.
