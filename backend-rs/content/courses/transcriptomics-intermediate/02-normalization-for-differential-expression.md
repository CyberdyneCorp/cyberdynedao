
# Normalization for differential expression

TPM and CPM correct depth and length but assume libraries are *comparable in
composition*. They are not: if a few genes dominate one condition, they "steal"
reads from everything else, biasing simple per-million scaling. Differential
expression tools therefore use **composition-aware** normalization.

- **DESeq2 — median of ratios**: compute, for each gene, the ratio of its count
  to a **geometric mean** across samples; the sample's **size factor** is the
  **median** of these ratios. Robust to a few highly variable genes.
- **edgeR — TMM** (trimmed mean of M-values): estimate a scaling factor from the
  trimmed set of log-ratios, excluding extreme genes.

```mermaid
flowchart TB
  RAW["Raw counts"] --> GEO["DESeq2: ratio to geometric mean"]
  RAW --> MV["edgeR: log-ratios (M-values)"]
  GEO --> SF["Size factor = median of ratios"]
  MV --> TMM["TMM scaling factor"]
  SF --> NORM["Normalized counts"]
  TMM --> NORM
```

The **median** is the key robustness trick: it ignores the handful of strongly
differential genes that would distort a mean. A normalization factor near 1
means a sample is typical; values drift from 1 as library composition shifts:

```plot
{"title": "Size factor scales a library to a common reference", "xLabel": "relative library composition", "yLabel": "scaling applied", "xRange": [0, 10], "yRange": [0, 2], "grid": true, "functions": [{"expr": "2*x/(x+5)", "label": "size factor", "color": "#16a34a"}]}
```

**Next:** testing for differential expression and shrinkage.
