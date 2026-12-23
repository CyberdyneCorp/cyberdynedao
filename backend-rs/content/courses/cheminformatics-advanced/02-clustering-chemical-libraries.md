
# Clustering chemical libraries

**Clustering** groups a library into families of similar molecules to pick
diverse representatives, deduplicate series, or summarise screening hits. The
chemist's classic is the **Taylor–Butina** algorithm: using a Tanimoto
threshold, it greedily forms clusters around the most-connected molecules
(those with the most neighbours above threshold), assigning leftovers as
singletons. It is *deterministic* and needs no preset cluster count.

Alternatives include **k-means** on descriptor vectors (needs $k$ and a
Euclidean space), **hierarchical** clustering (a dendrogram, no fixed $k$), and
**sphere exclusion** for diversity picking.

```mermaid
flowchart LR
  A[Fingerprints] --> B[Pairwise Tanimoto]
  B --> C{Above threshold?}
  C -->|yes| D[Same cluster]
  C -->|no| E[New centroid]
  D & E --> F[Cluster set]
  F --> G[Pick representatives]
```

A key design choice is the **similarity threshold**: too high and almost every
molecule is its own singleton; too low and everything collapses into one giant
cluster. The number of clusters therefore falls as the threshold loosens,
typically a smooth decay — tuning it for a useful, interpretable partition is
the art.

```plot
{"title": "Cluster count vs Tanimoto threshold (loosening)", "xLabel": "1 - threshold (looser ->)", "yLabel": "relative cluster count", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "clusters merge", "color": "#16a34a"}]}
```

**Next:** building these workflows with RDKit.
