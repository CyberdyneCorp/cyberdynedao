
# Biological networks and graphs

A cell's interactions are naturally a **graph**: **nodes** are molecules,
**edges** are interactions. Several network types matter. **Protein–protein
interaction (PPI)** networks (databases like STRING, BioGRID) have undirected
edges. **Gene regulatory networks (GRNs)** are directed: a transcription factor
activates or represses a target. **Metabolic networks** connect metabolites
through enzyme-catalysed reactions. **Signalling networks** carry directed
information from receptors to effectors.

Graph metrics summarise structure. A node's **degree** is its number of edges;
**hubs** are high-degree nodes, often essential. The **clustering coefficient**
measures how interconnected a node's neighbours are. Many biological networks
are **scale-free**: their degree distribution follows a power law
$P(k) \sim k^{-\gamma}$, so most nodes have few links and a few hubs have many.

```mermaid
flowchart LR
  TF["Transcription factor"] -->|activates| G1["Gene A"]
  TF -->|represses| G2["Gene B"]
  G1 --> P1["Protein A"]
  P1 -.interacts.- P2["Protein B"]
```

The hallmark power-law degree distribution falls off steeply, so hubs are rare
but dominant:

```plot
{"title": "Scale-free degree distribution P(k) ~ k^-2.2", "xLabel": "degree k", "yLabel": "P(k)", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(x^2.2)", "label": "P(k)", "color": "#dc2626"}]}
```

**Next:** following information along pathways.
