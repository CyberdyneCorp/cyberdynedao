
# Molecular docking

**Docking** predicts how a ligand binds a target by searching for the
**pose** — position, orientation and conformation — that best fits the binding
site. It answers two questions: *where/how* (the search/sampling problem) and
*how well* (the scoring problem). Programs such as **AutoDock Vina**, **Glide**
and **GOLD** dominate practice.

Search algorithms include genetic algorithms (GOLD), incremental fragment
growth (DOCK, FlexX) and Monte-Carlo / gradient methods (Vina). The ligand is
usually treated as flexible (rotatable bonds sampled) against a mostly rigid
receptor — though induced-fit and ensemble docking relax this. Combinatorial
explosion of conformations is the central computational challenge.

```mermaid
flowchart LR
  REC["Prepared receptor"] --> GRID["Define binding-site grid"]
  LIG["Prepared ligand"] --> SAMP["Sample poses (search)"]
  GRID --> SAMP
  SAMP --> SCORE["Score each pose"]
  SCORE --> POSE["Top-ranked binding pose"]
```

The conformational search space grows roughly exponentially with the number of
rotatable bonds, so efficient sampling matters enormously:

```plot
{"title": "Search space vs ligand rotatable bonds", "xLabel": "rotatable bonds", "yLabel": "relative conformations", "xRange": [0, 10], "yRange": [0, 20], "grid": true, "functions": [{"expr": "exp(0.3*x)", "label": "exponential growth", "color": "#dc2626"}]}
```

**Next:** the scoring functions that rank docked poses.
