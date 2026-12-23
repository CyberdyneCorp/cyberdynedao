
# Network & graph visualisation

Protein–protein interaction maps, gene-regulatory networks and metabolic pathways
are **graphs** $G=(V,E)$, and their layout determines whether structure is
visible. **Force-directed** algorithms (Fruchterman–Reingold, ForceAtlas2) treat
edges as springs and nodes as mutually repelling charges, settling into a
low-energy layout where tightly connected modules cluster together.

Encode graph properties onto visual channels: **node size** for degree or
expression, **colour** for community/module, **edge width** for interaction
confidence. Tools like Cytoscape and Gephi are standard in systems biology.

```mermaid
flowchart LR
  A[Edge list] --> B[Build graph]
  B --> C[Compute centrality]
  C --> D[Force-directed layout]
  D --> E[Encode degree / module]
```

Beware the **"hairball"**: dense graphs (thousands of edges) collapse into an
uninformative tangle. Remedies include filtering by edge weight, extracting the
backbone, collapsing communities into meta-nodes, or switching to a **matrix
view** (an adjacency heatmap), which scales far better for dense graphs and makes
clusters appear as on-diagonal blocks once rows are ordered by community.

```plot
{"title": "Degree distribution of a scale-free network", "xLabel": "Degree k", "yLabel": "P(k) (relative)", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(x^2)", "label": "Power law P(k) ~ k^-2", "color": "#dc2626"}]}
```

**Next:** visualising the genome itself.
