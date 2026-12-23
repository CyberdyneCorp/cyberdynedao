
# Unsupervised structure: PCA and clustering

When no labels exist, **unsupervised** methods reveal structure.
**Principal component analysis (PCA)** finds orthogonal directions (principal
components) capturing maximal variance, projecting thousands of genes onto a few
axes. The first components often correspond to dominant biological or technical
signals (cell type, batch).

```mermaid
flowchart LR
  X["High-dim expression"] --> CENTER["Center / scale"]
  CENTER --> COV["Covariance structure"]
  COV --> PC["Principal components"]
  PC --> VIS["2D/3D visualization & clustering"]
```

**Clustering** then groups samples: **k-means** partitions into $k$ spherical
clusters by minimising within-cluster variance; **hierarchical** clustering
builds a dendrogram; **graph-based** methods (Louvain, Leiden) dominate
single-cell analysis. Non-linear embeddings (**UMAP**, **t-SNE**) are used for
visualisation but distort global distances, so cluster on the data, not the
embedding.

The variance explained accumulates across components and saturates — a **scree
plot** shows how few components capture most signal:

```plot
{"title": "Cumulative variance explained vs components", "xLabel": "number of components", "yLabel": "cumulative variance explained", "xRange": [0, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - exp(-0.3*x)", "label": "first PCs capture most variance", "color": "#2563eb"}]}
```

**Next:** selecting features without fooling yourself.
