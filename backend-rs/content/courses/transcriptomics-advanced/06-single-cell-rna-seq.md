
# Single-cell RNA-seq

**Single-cell RNA-seq (scRNA-seq)** measures expression in individual cells,
revealing heterogeneity hidden by bulk averaging. Droplet platforms (**10x
Genomics**) tag each cell with a **cell barcode** and each molecule with a
**unique molecular identifier (UMI)**, so PCR duplicates collapse to true
molecule counts.

The data are **sparse** (most genes are zero in any cell — dropout) and
high-dimensional. A standard pipeline (Seurat, Scanpy): filter cells by QC
metrics, **normalize** (log or SCTransform), select **highly variable genes**,
reduce dimensions with **PCA → UMAP/t-SNE**, **cluster** (Leiden/Louvain), and
annotate cell types by **marker genes**.

```mermaid
flowchart LR
  DROP["Droplets: barcode + UMI"] --> QC["QC filter cells"]
  QC --> NORM["Normalize + HVG"]
  NORM --> PCA["PCA"]
  PCA --> UMAP["UMAP / clustering (Leiden)"]
  UMAP --> ANN["Annotate cell types"]
```

A core trade-off is **depth vs cell number** at fixed budget: more cells improve
population coverage but each is shallowly sampled, so genes detected per cell
saturates with reads:

```plot
{"title": "Genes detected per cell saturate with reads", "xLabel": "reads per cell (relative)", "yLabel": "genes detected", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "genes detected", "color": "#16a34a"}]}
```

**Next:** long-read, spatial and deep-learning frontiers.
