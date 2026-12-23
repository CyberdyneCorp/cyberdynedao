
# Sizing, shape and topology optimization

Structural optimization comes in three flavours of increasing design freedom:

- **Sizing** keeps the geometry fixed and tunes parameters — bar cross-sections,
  plate thicknesses. The simplest, but it cannot change *where* material is.
- **Shape** moves the boundaries of an existing layout (fillet radii, hole
  positions) but cannot change the number of holes — the **topology** is fixed.
- **Topology** decides connectivity itself: how many holes, how the load paths
  branch. It is the most general and the hardest.

```mermaid
flowchart LR
  S["Sizing: tune dimensions"] --> H["Shape: move boundaries"]
  H --> T["Topology: change connectivity"]
  T --> N["Final design"]
```

A useful contrast is the design space. Sizing explores a low-dimensional vector;
topology explores a value per element, so the dimension equals the number of
elements (often $10^5$–$10^7$). That richness is why topology optimization needs
gradient information and clever updates rather than brute-force search.

```plot
{"title": "Design freedom vs problem dimension", "xLabel": "method (sizing -> topology)", "yLabel": "log10 design variables", "xRange": [0, 3], "yRange": [0, 7], "grid": true, "functions": [{"expr": "2*x + 1", "label": "growth of design space", "color": "#16a34a"}]}
```

In practice a workflow runs topology optimization first for concept layout, then
shape and sizing to clean it up for manufacture.

**Next:** the density approach and the SIMP model.
