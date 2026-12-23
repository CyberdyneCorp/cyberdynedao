# Molecular docking and scoring

**Docking** predicts how a ligand binds in a protein pocket and estimates the
binding affinity. It has two parts: a **search** over poses (position,
orientation, conformation) and a **scoring function** that ranks them.

Scoring functions approximate the binding free energy by summing physically
motivated terms — van der Waals, electrostatics, hydrogen bonds, desolvation:

$$\Delta G_{\text{bind}} \approx \sum_i w_i\, E_i$$

Binding strength relates to the dissociation constant by
$\Delta G = RT \ln K_d$, so tighter binders (smaller $K_d$) have more negative
$\Delta G$. The fraction of receptor bound follows a saturating curve in ligand
concentration.

```plot
{"title": "Receptor occupancy vs ligand concentration", "xLabel": "[ligand] / Kd", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  P[Protein pocket] --> S[Pose search]
  Lig[Ligand] --> S
  S --> SF[Scoring function]
  SF --> Rank[Rank poses by deltaG]
```

Tools include **AutoDock Vina**, **Glide** and **GOLD**. Classical scoring
functions are fast but noisy; ML-based scoring (e.g. GNN rescoring) increasingly
improves pose ranking.

**Next:** scaffolds and how chemists reason about series.
