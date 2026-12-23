
# Single-cell RNA-seq analysis

Single-cell RNA-seq (scRNA-seq) measures expression in *each cell*, giving a
sparse genes x cells matrix with thousands of cells. Bioconductor's
**SingleCellExperiment** container plus **scran**/**scater** (or the Seurat
ecosystem) drive the workflow.

Standard steps:

1. **Quality control** — drop cells with too few genes or high mitochondrial
   fraction (dying cells).
2. **Normalisation** — deconvolution size factors (scran) for the sparse,
   variable depth.
3. **Feature selection** — keep highly variable genes.
4. **Dimensionality reduction** — PCA, then **UMAP**/t-SNE for visualisation.
5. **Clustering** — graph-based (shared-nearest-neighbour + Louvain/Leiden) to
   call cell types.

```mermaid
flowchart LR
  A[Cells x genes] --> B[QC filter]
  B --> C[Normalise]
  C --> D[Select HVGs]
  D --> E[PCA -> UMAP]
  E --> F[Graph clustering -> cell types]
```

PCA variance explained drops off steeply across components — the "elbow" guides
how many PCs to keep before clustering:

```plot
{"title": "Scree: variance explained per PC", "xLabel": "principal component", "yLabel": "variance explained", "xRange": [1,10], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "elbow decay", "color": "#16a34a"}]}
```

Each cluster's **marker genes** (differential expression vs the rest) name the
cell type — the biological payoff of the whole pipeline.

**Next:** machine learning on omics data.
