
# Multiple testing & FDR in genomics

A microarray or RNA-seq experiment tests thousands of genes at once. At α = 0.05,
testing 20,000 null genes yields ~1,000 **false positives** by chance alone — the
**multiple-comparisons problem**.

Two control philosophies:
- **Family-wise error rate (FWER)**: probability of *any* false positive.
  **Bonferroni** uses threshold $\alpha/m$ — strict, low power for large $m$.
- **False discovery rate (FDR)**: expected *proportion* of false positives among
  the calls. **Benjamini–Hochberg (BH)** sorts p-values $p_{(1)}\le\dots\le p_{(m)}$
  and finds the largest $k$ with $p_{(k)} \le \frac{k}{m}\,q$.

```mermaid
flowchart LR
  A[m p-values] --> B[Sort ascending]
  B --> C[BH threshold k over m times q]
  C --> D[Call discoveries]
  D --> E[Report q-values]
```

FDR is the right currency for discovery science: tolerating a small, known false
fraction recovers far more true signals than Bonferroni. The BH cutoff line rises
linearly with rank — points below it are declared significant:

```plot
{"title": "Benjamini–Hochberg threshold (q = 0.1)", "xLabel": "rank k / m", "yLabel": "p-value cutoff", "xRange": [0, 1], "yRange": [0, 0.1], "grid": true, "functions": [{"expr": "0.1*x", "label": "(k/m)·q", "color": "#16a34a"}]}
```

Report **q-values** (the minimum FDR at which a gene is called) alongside raw
p-values.

**Next:** models for clustered and hierarchical data.
