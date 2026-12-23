
# Why single cell? The limits of bulk

Classic **bulk RNA-seq** grinds up a tissue and measures the *average*
expression across millions of cells. That average can be misleading: a gene that
looks "moderately expressed" in bulk may be **silent in 90% of cells and very
high in 10%** — two completely different biological stories with the same mean.
Bulk also cannot tell you *which* cell types are present or in what proportions.

**Single-cell RNA sequencing (scRNA-seq)** measures the transcriptome of each
cell separately, recovering the full **distribution** of expression, not just its
mean. This reveals rare populations (e.g. stem cells, a handful of malignant
clones), continuous states (differentiation), and cell-type composition.

```mermaid
flowchart LR
  TISSUE["Tissue (mixed cells)"] --> BULK["Bulk RNA-seq: one average profile"]
  TISSUE --> SC["scRNA-seq: one profile per cell"]
  SC --> TYPES["Cell types & states"]
  SC --> RARE["Rare populations"]
```

Consider a gene whose true mean is identical in two samples but whose
cell-to-cell distribution differs. A bulk assay reports only the mean (a flat
average); single-cell recovers the bimodal shape, here sketched as the
fraction of cells expressing at a given level:

```plot
{"title": "Bulk hides distribution shape", "xLabel": "expression level", "yLabel": "fraction of cells", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-(x-2)^2)+0.6*exp(-(x-7)^2)", "label": "true per-cell distribution", "color": "#2563eb"}, {"expr": "0.5", "label": "bulk average", "color": "#dc2626"}]}
```

**Next:** what scRNA-seq actually measures.
