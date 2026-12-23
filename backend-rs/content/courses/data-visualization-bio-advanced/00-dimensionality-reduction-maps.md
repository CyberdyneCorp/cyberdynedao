
# Dimensionality reduction maps

Single-cell RNA-seq yields a matrix of ~$20{,}000$ genes by hundreds of
thousands of cells. To *see* it we project to 2-D. **PCA** is the linear
baseline: it finds orthogonal axes of maximal variance, so distances and global
structure are faithful, but it cannot unfold curved manifolds. Nonlinear
embeddings — **t-SNE** and **UMAP** — are designed instead to preserve *local
neighbourhoods*, producing the familiar islands of cell types.

t-SNE minimises the KL divergence between neighbour probabilities in high and low
dimensions; UMAP optimises a fuzzy-simplicial graph and is faster with better
global structure. Both are **stochastic and parameterised** — t-SNE's
*perplexity* and UMAP's *n_neighbors* trade local against global detail.

```mermaid
flowchart LR
  A[Cell x gene matrix] --> B[PCA: top 50 PCs]
  B --> C[Neighbour graph]
  C --> D[UMAP / t-SNE 2D]
  D --> E[Colour by cluster / gene]
```

The critical caveat for readers and authors: in t-SNE and UMAP, **distances
between clusters and cluster sizes are not meaningful** — only neighbour
membership is. Never read a gap between two blobs as a quantitative distance, and
always report the parameters, since different settings yield qualitatively
different maps.

```plot
{"title": "Neighbour weight vs distance (UMAP-like)", "xLabel": "Distance in embedding", "yLabel": "Edge weight", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+(x/2)^2)", "label": "Low-dim affinity", "color": "#2563eb"}]}
```

**Next:** drawing networks and graphs.
