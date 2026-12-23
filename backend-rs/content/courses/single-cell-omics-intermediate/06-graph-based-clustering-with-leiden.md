
# Graph-based clustering with Leiden

Single-cell clustering is dominated by **graph-based community detection**, not
k-means. First build a **k-nearest-neighbour (kNN) graph** in PC space (each cell
links to its k most similar cells), often refined into a **shared nearest
neighbour (SNN)** graph weighted by neighbour overlap. Then partition the graph
into densely connected **communities** — the clusters.

The **Leiden** algorithm optimizes **modularity** $Q$: it rewards more edges
inside communities than expected by chance.

$$Q = \frac{1}{2m}\sum_{ij}\left(A_{ij} - \frac{k_i k_j}{2m}\right)\delta(c_i,c_j)$$

Leiden improved on **Louvain** by guaranteeing **well-connected** communities
(Louvain could yield internally disconnected clusters). A **resolution**
parameter tunes granularity: higher resolution -> more, smaller clusters.

```mermaid
flowchart LR
  PCA["PCs"] --> KNN["kNN / SNN graph"]
  KNN --> LEIDEN["Leiden community detection"]
  LEIDEN --> CLUSTERS["Clusters"]
  RES["resolution parameter"] --> LEIDEN
```

Cluster count grows monotonically with the resolution parameter, so it is tuned
to match known biology (and checked for over-splitting):

```plot
{"title": "Cluster count rises with Leiden resolution", "xLabel": "resolution", "yLabel": "number of clusters", "xRange": [0, 2], "yRange": [0, 20], "grid": true, "functions": [{"expr": "2+8*x", "label": "clusters vs resolution", "color": "#16a34a"}]}
```

**Next:** turning clusters into cell types.
