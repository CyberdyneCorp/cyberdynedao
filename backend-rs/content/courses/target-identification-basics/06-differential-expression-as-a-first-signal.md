
# Differential expression as a first signal

One of the earliest computational signals for a target is **differential
expression (DE)**: a gene whose transcript level changes between disease and
healthy tissue is a candidate worth examining. We compare expression across
groups and ask which genes move *and* by how much, reliably.

The standard summary is the **log2 fold-change** ($\log_2 FC$) — the ratio of
mean expression in disease versus control on a log scale — paired with a
statistical test. A volcano plot places $\log_2 FC$ on the x-axis and statistical
significance ($-\log_{10} p$) on the y-axis; genes in the upper corners are large,
confident changes.

```mermaid
flowchart LR
  RAW["Counts / intensities"] --> NORM["Normalise"]
  NORM --> TEST["Per-gene test (disease vs control)"]
  TEST --> FC["log2 fold-change"]
  TEST --> P["p-value -> FDR"]
  FC --> VOLC["Volcano plot & ranking"]
  P --> VOLC
```

A fold-change alone is not enough: with thousands of genes tested, some look
extreme by chance, so we control the **false discovery rate (FDR)** (e.g.
Benjamini–Hochberg). Importantly, DE is *correlative* — a gene may change because
it *drives* disease or merely *responds* to it. DE points the flashlight; later
lessons add the evidence that tells driver from passenger.

The relationship between fold-change and the underlying ratio is exponential:
a $\log_2 FC$ of 1 means a 2-fold change, 2 means 4-fold, 3 means 8-fold.

```plot
{"title": "Fold-change grows exponentially with log2 fold-change", "xLabel": "log2 fold-change", "yLabel": "linear fold-change", "xRange": [0, 5], "yRange": [0, 32], "grid": true, "functions": [{"expr": "2^x", "label": "fold-change = 2^(log2FC)", "color": "#dc2626"}]}
```

**Next:** putting genes into pathways.
