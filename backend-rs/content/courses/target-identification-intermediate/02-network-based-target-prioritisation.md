
# Network-based target prioritisation

Targets do not act alone, so their position in interaction networks is
informative. Given a protein–protein interaction graph (STRING, BioGRID), we
prioritise candidates by **topology** and by **proximity to known disease
genes**. Two ideas dominate.

**Centrality**: degree (number of partners), betweenness (how often a node lies
on shortest paths), and eigenvector/PageRank centrality (importance weighted by
neighbours' importance). High-centrality **hubs** are often essential.

**Guilt by association / network propagation**: starting from known disease
"seed" genes, a **random walk with restart (RWR)** diffuses signal across edges;
nodes that accumulate high stationary probability are guilty by proximity. This
is the engine behind tools like **NetWAS** and many "module"-based methods.

```mermaid
flowchart LR
  SEEDS["Known disease genes (seeds)"] --> RWR["Random walk with restart"]
  PPI["PPI network"] --> RWR
  RWR --> SCORE["Diffusion / proximity scores"]
  SCORE --> MOD["Disease module detection"]
  MOD --> CAND["Ranked candidate targets"]
```

Random walk with restart obeys $p_{t+1} = (1-r)\,W p_t + r\,p_0$, where $W$ is the
column-normalised adjacency, $r$ the restart probability and $p_0$ the seed
vector; iterating to convergence gives the proximity score. Many real PPI
networks are **scale-free**: their degree distribution follows a power law,
$P(k) \sim k^{-\gamma}$, so a few hubs have very many connections.

```plot
{"title": "Scale-free degree distribution (power law)", "xLabel": "node degree k", "yLabel": "fraction of nodes P(k)", "xRange": [1, 20], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/x^2", "label": "P(k) ~ k^-2", "color": "#dc2626"}]}
```

**Next:** human genetics as causal evidence.
