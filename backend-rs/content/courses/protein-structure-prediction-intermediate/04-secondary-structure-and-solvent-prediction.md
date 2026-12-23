
# Secondary-structure and solvent prediction

Predicting per-residue **secondary structure** (helix H, strand E, coil C) and
**solvent accessibility** is a classic intermediate task and a useful feature for
full 3D prediction. Early methods (Chou-Fasman, GOR) used amino-acid
propensities; the leap came with **profile-based neural networks** — **PSIPRED**
fed a PSI-BLAST profile into a network and reached ~80% three-state accuracy
(**Q3**).

The reason profiles help: conservation patterns reflect structural constraints
that a single sequence hides. Modern predictors use deep networks and report Q3
or the more granular eight-state Q8 accuracy.

```mermaid
flowchart LR
  MSA["MSA / profile"] --> FEAT["Per-position features"]
  FEAT --> NN["Neural network"]
  NN --> SS["H / E / C per residue"]
  NN --> ACC["Solvent accessibility"]
```

Accuracy improves with profile depth but plateaus near the ~88% theoretical
ceiling set by disagreement among experimental assignment methods (DSSP vs
STRIDE). The accuracy-vs-information curve is saturating:

```plot
{"title": "Q3 accuracy vs profile information", "xLabel": "profile information (arb.)", "yLabel": "Q3 accuracy", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.9*x/(x+1)", "label": "Q3", "color": "#2563eb"}]}
```

**Next:** the coevolution breakthrough.
