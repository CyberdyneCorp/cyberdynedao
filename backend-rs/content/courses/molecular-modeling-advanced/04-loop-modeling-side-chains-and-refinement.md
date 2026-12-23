
# Loop modeling, side chains and refinement

Cores copy well from templates; the hard parts are **loops** (insertions/deletions
with no template) and **side-chain placement**. These regions often carry function —
active-site loops, binding specificity — so getting them right matters.

**Loop modeling** uses two approaches: **knowledge-based**, searching a database of
loop fragments matching the anchor geometry and length; and **ab initio**, sampling
loop conformations and scoring them (e.g. **MODELLER's** loop refinement, **Rosetta's**
KIC/CCD, **next-generation KIC**). **Side-chain modeling** places rotamers from a
**backbone-dependent rotamer library** (Dunbrack) and resolves clashes by optimization
(**SCWRL4**, dead-end elimination, simulated annealing). Final **refinement** relieves
strain and improves geometry via energy minimization or short **molecular dynamics**,
ideally guided by a physically realistic energy and validated afterward.

```mermaid
flowchart TB
  MODEL["Core model"] --> LOOPS["Loop modeling"]
  LOOPS --> KB["Knowledge-based fragments"]
  LOOPS --> AB["Ab initio sampling (KIC/CCD)"]
  MODEL --> SC["Side chains: rotamer library"]
  SC --> OPT["SCWRL4 / dead-end elimination"]
  KB --> REFINE["Refine: minimization / short MD"]
  AB --> REFINE
  OPT --> REFINE
```

Loop prediction difficulty rises steeply with **loop length**: short loops are nearly
solved, but accuracy falls off as the loop grows and the conformational space explodes:

```plot
{"title": "Loop prediction accuracy vs length (stylised)", "xLabel": "loop length (residues)", "yLabel": "relative accuracy", "xRange": [1, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.25*x)", "label": "accuracy decaying with loop length", "color": "#dc2626"}]}
```

**Next:** assembling a complete, simulation-ready system.
