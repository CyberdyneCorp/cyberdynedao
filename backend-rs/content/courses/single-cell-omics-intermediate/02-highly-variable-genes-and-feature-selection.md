
# Highly variable genes and feature selection

Of ~20,000 genes, most are either off or uniformly "housekeeping" — they add
**noise, not structure**. Feature selection keeps the **highly variable genes
(HVGs)**, typically the top **2,000-3,000**, that vary more than expected given
their mean expression. Restricting to HVGs sharpens cell-type signal and speeds
up everything downstream.

The challenge is that, under technical (Poisson/NB) noise, **variance naturally
rises with the mean**, so the raw variance favours highly expressed genes. HVG
methods correct for this: Seurat's *vst* fits a mean-variance trend and ranks
genes by **standardized variance**; Scanpy's *seurat* and *cell_ranger* flavours
bin genes by mean and score **dispersion** within each bin.

```mermaid
flowchart LR
  GENES["All genes"] --> TREND["Fit mean-variance trend"]
  TREND --> RESID["Excess variance above trend"]
  RESID --> RANK["Rank genes"]
  RANK --> HVG["Top ~2000 HVGs"]
```

A gene is "highly variable" when its observed variance sits **above** the
expected technical trend; genes near or below the curve are dropped:

```plot
{"title": "HVGs sit above the technical mean-variance trend", "xLabel": "mean expression", "yLabel": "variance", "xRange": [0, 10], "yRange": [0, 12], "grid": true, "functions": [{"expr": "x", "label": "expected (technical) trend", "color": "#2563eb"}, {"expr": "x+2", "label": "HVG threshold band", "color": "#16a34a"}]}
```

**Next:** compressing the data with PCA.
