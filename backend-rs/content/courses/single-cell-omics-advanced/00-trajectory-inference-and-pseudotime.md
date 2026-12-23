
# Trajectory inference and pseudotime

Many biological processes — differentiation, the cell cycle, activation — are
**continuous**, not discrete clusters. **Trajectory inference** orders cells
along these continua and assigns each a **pseudotime**: a scalar estimating how
far it has progressed, inferred from transcriptomic similarity rather than a
clock.

Methods build a graph or tree over cells and compute distances from a chosen
**root**. **Slingshot** fits smooth principal curves through clusters;
**Monocle 3** learns a principal graph allowing branches; **PAGA** (Scanpy)
abstracts clusters into a coarse connectivity graph that preserves global
topology, useful as a trustworthy backbone for an embedding.

```mermaid
flowchart LR
  CELLS["Cells in PC space"] --> GRAPH["Graph / principal curve"]
  ROOT["Root cell / cluster"] --> PT["Pseudotime ordering"]
  GRAPH --> PT
  PT --> DYN["Gene dynamics along pseudotime"]
```

Plotting a gene against pseudotime reveals dynamics: transient genes peak then
fall; a lineage-priming transcription factor may rise monotonically. A classic
transient activation peak looks like:

```plot
{"title": "Transient gene expression along pseudotime", "xLabel": "pseudotime", "yLabel": "expression", "xRange": [0, 10], "yRange": [0, 4], "grid": true, "functions": [{"expr": "4*x*exp(-0.6*x)", "label": "transient peak", "color": "#2563eb"}]}
```

**Next:** adding direction with RNA velocity.
