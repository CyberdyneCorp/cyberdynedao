
# Computational methods: MD and flux analysis

Static structures are only the start; biochemistry is dynamic. **Molecular
dynamics (MD)** simulation integrates Newton's equations for every atom under a
**force field** (AMBER, CHARMM, OpenMM) to watch proteins flex, ligands bind and
membranes fluctuate over nanoseconds to microseconds. MD reveals conformational
ensembles invisible to a single crystal structure and, with enhanced-sampling
methods (metadynamics, free-energy perturbation), estimates binding free
energies for **structure-based drug design**.

```mermaid
flowchart LR
  STR["Structure + force field"] --> INT["Integrate Newton's equations"]
  INT --> TRAJ["Trajectory (ns–μs)"]
  TRAJ --> ENS["Conformational ensemble"]
  ENS --> DG["Binding free energy → drug design"]
```

At the systems scale, **constraint-based modelling** treats metabolism as a
network. **Flux balance analysis (FBA)** assumes steady state (no metabolite
accumulates), so the stoichiometric matrix times the flux vector is zero,
$\mathbf{S}\,\mathbf{v} = 0$. Within that null space and reaction bounds, linear
programming finds the flux distribution that maximises an objective such as
biomass growth or ATP yield — predicting genome-scale phenotypes from
stoichiometry alone, without kinetic parameters.

The cost of MD scales steeply with system size (long-range interactions dominate),
roughly with the square of the atom count:

```plot
{"title": "MD compute cost vs system size", "xLabel": "atoms (thousands)", "yLabel": "relative cost", "xRange": [0, 10], "yRange": [0, 100], "grid": true, "functions": [{"expr": "x^2", "label": "≈ O(N^2) interactions", "color": "#dc2626"}]}
```

Coupled with machine learning — ML force fields, generative enzyme design and
omics-trained models — these methods make biochemistry increasingly predictive.

**Next:** test your grasp of integration, regulation and computation.
