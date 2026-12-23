# Docking the shortlist

The screen's top compounds are passed to **molecular docking**, which predicts
how each ligand binds the target pocket and estimates affinity. Docking has two
parts: a **search** over poses (position, orientation, conformation) and a
**scoring function** ranking them.

Scoring functions approximate binding free energy as a sum of physical terms —
van der Waals, electrostatics, hydrogen bonds, desolvation:

$$\Delta G_{\text{bind}} \approx \sum_i w_i\, E_i$$

Affinity relates to the dissociation constant by $\Delta G = RT \ln K_d$, so
tighter binders (smaller $K_d$) have more negative $\Delta G$. Receptor
occupancy saturates with ligand concentration.

```plot
{"title": "Receptor occupancy vs ligand concentration", "xLabel": "[ligand] / Kd", "yLabel": "fraction bound", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "occupancy", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Pocket[Target pocket] --> Search[Pose search]
  Lig[Shortlisted ligand] --> Search
  Search --> SF[Scoring function]
  SF --> Pose[Top pose + deltaG]
  Pose --> Inspect[Visual + interaction check]
```

Tools include **AutoDock Vina**, **Glide** and **GOLD**. Classical scores are
fast but noisy, so always inspect the pose: are key interactions present, or is
the score an artifact? Docking ranks, it does not prove.

**Next:** generating brand-new molecules to feed the loop.
