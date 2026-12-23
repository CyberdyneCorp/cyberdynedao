
# Chemical space and dimensionality reduction

**Chemical space** is the abstract high-dimensional space whose axes are
molecular features (descriptors or fingerprint bits). Each molecule is a point;
"nearby" points are structurally similar. The space is vast — enumerations of
drug-like molecules reach ~$10^{60}$ — so the goal is to *navigate* and
*visualise* it rather than enumerate it.

Because feature vectors have hundreds to thousands of dimensions, we project
them to 2D for inspection. **PCA** finds orthogonal directions of maximum
variance (linear); **t-SNE** and **UMAP** preserve local neighbourhoods
(non-linear), revealing clusters of related chemotypes.

```mermaid
flowchart LR
  A[Fingerprints high-D] --> B[PCA / UMAP / t-SNE]
  B --> C[2D embedding]
  C --> D[Visualise clusters]
  D --> E[Diversity / coverage analysis]
```

A practical concern is the **curse of dimensionality**: in high dimensions,
distances concentrate and pairwise contrasts shrink, so similarity becomes less
discriminating. The contrast between nearest and farthest points decays as
dimensionality rises, which is exactly why reduction and careful metric choice
matter.

```plot
{"title": "Distance contrast vs dimensionality", "xLabel": "dimensions (scaled)", "yLabel": "relative contrast", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "contrast decays", "color": "#dc2626"}]}
```

**Next:** grouping molecules with clustering.
