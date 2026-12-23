
# Co-expression networks and WGCNA

**WGCNA** (Weighted Gene Co-expression Network Analysis) groups genes that vary
together across samples into **modules**, then relates modules to traits. Rather
than thresholding correlations into a hard (0/1) network, WGCNA raises the
absolute correlation to a **soft-thresholding power** $\beta$:

$$a_{ij} = |\text{cor}(i,j)|^{\beta}$$

This emphasizes strong correlations and suppresses weak, noisy ones, yielding a
network that better approximates **scale-free** topology. Modules are found by
hierarchical clustering on the **topological overlap measure (TOM)**, summarized
by their first principal component (the **module eigengene**), and correlated
with phenotypes; central genes are **hubs**.

```mermaid
flowchart LR
  EXPR["Expression matrix"] --> COR["Pairwise correlation"]
  COR --> SOFT["Soft threshold (^beta)"]
  SOFT --> TOM["Topological overlap"]
  TOM --> MOD["Modules (clustering)"]
  MOD --> EIG["Module eigengene -> trait"]
```

Raising correlations to a power $\beta>1$ is a nonlinear emphasis: a correlation
of 0.5 becomes 0.5^6 ≈ 0.016, while 0.9 stays ~0.53, sharply separating real
co-expression from noise:

```plot
{"title": "Soft-thresholding sharpens strong correlations", "xLabel": "absolute correlation", "yLabel": "adjacency (cor^6)", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x^6", "label": "adjacency", "color": "#16a34a"}]}
```

**Next:** measuring expression at isoform resolution.
