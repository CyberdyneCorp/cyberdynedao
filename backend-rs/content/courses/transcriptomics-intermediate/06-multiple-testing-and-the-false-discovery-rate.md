
# Multiple testing and the false discovery rate

A typical experiment tests ~15,000–20,000 genes simultaneously. At a raw
threshold of $p<0.05$, even with **no real differences** we would expect ~1,000
false positives. We must adjust for **multiple testing**.

Controlling the **family-wise error rate** (e.g. **Bonferroni**, dividing the
threshold by the number of tests) is far too strict for genomics. Instead we
control the **false discovery rate (FDR)** — the expected *proportion* of false
positives **among the genes we call significant** — using the
**Benjamini–Hochberg** procedure. An **adjusted p-value (q-value)** of 0.05 means
~5% of the called genes are expected to be false.

```mermaid
flowchart LR
  PVALS["Raw p-values (all genes)"] --> SORT["Rank ascending"]
  SORT --> BH["Benjamini-Hochberg"]
  BH --> Q["Adjusted p-values (FDR / q)"]
  Q --> SIG["Significant set at FDR 5%"]
```

Under the null, p-values are **uniform**; a real signal piles up extra small
p-values. The BH threshold rises with rank, accepting more genes as the evidence
density at small p increases. The number of expected false positives grows
linearly with how many tests you do at a fixed cutoff:

```plot
{"title": "Expected false positives grow with the number of tests", "xLabel": "tests (thousands)", "yLabel": "expected false positives", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "FP at p<0.001", "color": "#dc2626"}]}
```

**Next:** reading the standard DE diagnostic plots.
