
# Pharmacophore-based virtual screening

A validated pharmacophore becomes a **3D query** for searching large compound
libraries. Each database molecule must first be expanded into a set of plausible
**conformers** (it is flexible), then tested for whether any conformer can place
its features inside the query's feature spheres — a sub-graph matching problem.
Hits are ranked by geometric fit and feature coverage.

Screening performance is judged by **enrichment**: how much the screen
concentrates known actives near the top of the ranked list versus random. The
**enrichment factor** at the top x% is $EF_{x\%} = \frac{\text{actives found}/N_x}{\text{total actives}/N}$,
and the **ROC curve** (true-positive vs false-positive rate) summarizes ranking
quality; a good screen bows toward the top-left:

```plot
{"title": "ROC curve for a virtual screen", "xLabel": "false positive rate", "yLabel": "true positive rate", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "sqrt(x)", "label": "screen (AUC > 0.5)", "color": "#2563eb"}]}
```

Pharmacophore screening is fast and interpretable, and is often a *prefilter*
before the slower step of molecular docking, dramatically shrinking the library
that needs expensive scoring.

```mermaid
flowchart LR
  LIB["Compound library"] --> CONF["Generate conformers"]
  CONF --> MATCH["Match to 3D pharmacophore"]
  MATCH --> RANK["Rank by fit / enrichment"]
  RANK --> DOCK["Pass top hits to docking"]
```

**Next:** the boundary inside which predictions can be trusted.
