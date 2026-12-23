
# Dimensionality reduction: PCA to UMAP

Even after HVG selection, each cell lives in ~2,000-dimensional space, where
distances become unreliable (the **curse of dimensionality**). The pipeline
reduces dimensions in two stages.

**Principal component analysis (PCA)** finds orthogonal linear axes (principal
components) capturing the most variance. Keeping the top **~30-50 PCs**
denoises the data and captures the major axes of biological variation; PCA is
linear, fast and the input to the neighbour graph. The variance explained per
PC falls off sharply — an **elbow/scree plot** guides how many to keep:

```plot
{"title": "Scree plot: variance explained per principal component", "xLabel": "principal component", "yLabel": "variance explained (%)", "xRange": [1, 10], "yRange": [0, 30], "grid": true, "functions": [{"expr": "28*exp(-0.45*x)", "label": "variance per PC", "color": "#2563eb"}]}
```

**UMAP** and **t-SNE** then take the top PCs and produce a **2D embedding** for
visualization. They are **non-linear** and preserve **local** neighbourhoods.
Crucially: UMAP/t-SNE distances and cluster sizes are **not quantitatively
meaningful** — they are display tools, not the basis for clustering.

```mermaid
flowchart LR
  NORM["Normalized HVG matrix"] --> PCA["PCA (top ~30-50 PCs)"]
  PCA --> KNN["k-nearest-neighbour graph"]
  PCA --> UMAP["UMAP / t-SNE (2D plot)"]
  KNN --> CLUST["Clustering"]
```

**Next:** clustering cells into populations.
