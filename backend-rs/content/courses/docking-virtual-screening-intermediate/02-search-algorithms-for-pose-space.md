
# Search algorithms for pose space

Even rigid placement of a ligand is a 6-dimensional problem (3 translations, 3
rotations); flexible ligands add one dimension per rotatable torsion. Exhaustive
enumeration is impossible, so docking uses **search (sampling) algorithms** to find
low-score poses.

**Systematic / incremental-construction** methods build the ligand fragment by
fragment inside the pocket (e.g. DOCK's anchor-and-grow, FlexX). **Stochastic**
methods sample randomly with a bias toward better scores: **Monte Carlo** with
Metropolis acceptance, **simulated annealing**, **genetic algorithms** (GOLD,
AutoDock) and the **Lamarckian genetic algorithm**. AutoDock Vina uses an efficient
gradient-guided Monte Carlo variant.

```mermaid
flowchart LR
  SEARCH["Pose search"] --> SYS["Systematic\n(fragment build-up)"]
  SEARCH --> STO["Stochastic\nMC / SA / GA"]
  STO --> ANNEAL["Bias toward low score"]
```

Stochastic searches accept worse poses with a temperature-dependent probability so
they can escape local minima — the Metropolis criterion $p = \exp(-\Delta E / k_B
T)$:

```plot
{"title": "Metropolis acceptance probability vs energy increase", "xLabel": "energy increase (kT units)", "yLabel": "acceptance probability", "xRange": [0, 6], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-x)", "label": "p = exp(-dE/kT)", "color": "#dc2626"}]}
```

More search effort (more runs, more evaluations) improves the chance of finding the
global minimum but costs time. In practice we run several independent searches and
cluster the results, trusting a pose that recurs.

```plot
{"title": "Best score found improves with search effort", "xLabel": "evaluations (x1000)", "yLabel": "score gap to optimum", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "convergence", "color": "#16a34a"}]}
```

**Next:** modelling flexibility in ligand and receptor.
