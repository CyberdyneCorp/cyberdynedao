# Scaffolds, similarity and chemical space

Chemists rarely optimize one molecule; they optimize a **series** sharing a
core **scaffold** (a Bemis-Murcko framework: rings plus linkers, stripped of
side chains). Decorating a scaffold with different substituents (an **R-group**
analysis) lets a structure-activity relationship emerge.

The guiding heuristic is the **similarity principle**: structurally similar
molecules tend to have similar activity. Quantified by **Tanimoto similarity**
on fingerprints, it underpins ligand-based screening — but it fails at
**activity cliffs**, where a tiny structural change causes a huge activity
change, the hardest cases for any model.

```plot
{"title": "Similarity principle (with cliff residual)", "xLabel": "Tanimoto similarity", "yLabel": "P(similar activity)", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x", "label": "trend", "color": "#16a34a"}]}
```

```mermaid
flowchart TB
  C[Compound set] --> SC[Extract scaffolds]
  SC --> S1[Scaffold A series]
  SC --> S2[Scaffold B series]
  S1 --> R[R-group SAR]
  S2 --> R
```

Visualizing chemical space (e.g. with UMAP of fingerprints) reveals clusters,
diversity gaps and where a library is over- or under-explored.

**Next:** check your knowledge.
