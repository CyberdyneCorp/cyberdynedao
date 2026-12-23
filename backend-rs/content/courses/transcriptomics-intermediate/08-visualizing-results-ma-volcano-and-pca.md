
# Visualizing results: MA, volcano and PCA

DE output is summarized with a few canonical plots, each answering a different
question.

- **MA plot**: log2 fold change (M, y-axis) versus mean expression (A, x-axis).
  Reveals whether fold changes depend on expression level and exposes the need
  for **fold-change shrinkage** (DESeq2's `lfcShrink`), which pulls in noisy
  low-count estimates.
- **Volcano plot**: log2 fold change (x) versus $-\log_{10}$ p-value (y).
  Significant, large-effect genes sit in the upper corners.
- **PCA / sample clustering**: on **variance-stabilized** counts, checks whether
  samples group by biology rather than by batch — a key quality control.

```mermaid
flowchart LR
  RES["DE results"] --> MA["MA plot (M vs A)"]
  RES --> VOLC["Volcano (logFC vs -log10 p)"]
  VST["Variance-stabilized counts"] --> PCA["PCA / clustering"]
  PCA --> QC["Detect batch effects"]
```

Without shrinkage, low-count genes show wildly inflated fold changes; the
$-\log_{10}$ transform on the volcano y-axis stretches small p-values so the
strongest hits separate cleanly:

```plot
{"title": "The -log10 transform stretches small p-values", "xLabel": "p-value", "yLabel": "-log10(p)", "xRange": [0.001, 1], "yRange": [0, 3], "grid": true, "functions": [{"expr": "-log(x)/log(10)", "label": "-log10(p)", "color": "#2563eb"}]}
```

**Next:** turning gene lists into biological meaning.
