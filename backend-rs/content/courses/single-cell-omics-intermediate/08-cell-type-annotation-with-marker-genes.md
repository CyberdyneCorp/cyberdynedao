
# Cell-type annotation with marker genes

A cluster is just a number until it is **annotated** with a biological identity.
The classic approach is **differential expression**: for each cluster, find genes
**up-regulated versus the rest** (Scanpy's `rank_genes_groups`, Seurat's
`FindMarkers`, using Wilcoxon rank-sum or a t-test). The top markers are matched
against **canonical cell-type signatures** — e.g. **CD3D/CD3E** for T cells,
**CD19/MS4A1** for B cells, **CD14/LYZ** for monocytes, **PECAM1** for
endothelium.

```mermaid
flowchart LR
  CLUSTER["Cluster k"] --> DE["DE vs rest (Wilcoxon)"]
  DE --> MARKERS["Top up-regulated genes"]
  MARKERS --> MATCH["Match to known signatures"]
  MATCH --> LABEL["Cell-type label"]
```

A good marker is **specific** (expressed in the target type, off elsewhere) and
**sensitive** (expressed in most target cells). Automated tools help at scale:
**reference-based** classifiers (**SingleR**, **Azimuth**, **CellTypist**)
project query cells onto a labelled reference, and **scoring** methods compute a
per-cell signature score. A specific marker's expression rises steeply with the
fraction of true target cells in a cluster, behaving like a sigmoid switch:

```plot
{"title": "A good marker switches on in the target cell type", "xLabel": "marker expression level", "yLabel": "prob. cell is target type", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "specificity (sigmoid)", "color": "#2563eb"}]}
```

**Next:** test your single-cell analysis skills.
