
# Binding free-energy methods

Ranking affinity accurately requires more physics than a docking score.
**End-point** methods such as **MM-PBSA** / **MM-GBSA** estimate
$$\Delta G_{bind} = \langle E_{MM}\rangle + \langle G_{solv}\rangle -
T\langle S\rangle,$$
combining molecular-mechanics energy, an implicit-solvent (Poisson-Boltzmann or
Generalised-Born) solvation term and an entropy estimate, averaged over MD
snapshots. They are fast but approximate.

**Alchemical** methods are the gold standard for relative affinities.
**Free-energy perturbation (FEP)** and **thermodynamic integration (TI)**
gradually mutate one ligand into another through unphysical intermediate
$\lambda$ states, using the Zwanzig relation
$$\Delta G = -k_B T \ln \langle e^{-\Delta U / k_B T}\rangle.$$
A thermodynamic cycle then yields the **relative** binding free energy
$\Delta\Delta G$ between congeneric ligands, often within ~1 kcal/mol of
experiment.

```mermaid
flowchart LR
  MD["MD snapshots"] --> MMPBSA["MM-PBSA / MM-GBSA"]
  MD --> FEP["Alchemical FEP / TI"]
  MMPBSA --> RANK["Approximate ranking"]
  FEP --> DDG["Accurate ddG"]
  DDG --> DECISION["Synthesis decision"]
```

In TI the integrand $\langle \partial U / \partial \lambda \rangle$ is
integrated over $\lambda$ from 0 to 1; the area under that curve is $\Delta G$:

```plot
{"title": "TI integrand over the alchemical path", "xLabel": "coupling parameter lambda", "yLabel": "dU/dlambda (relative)", "xRange": [0, 1], "yRange": [-2, 4], "grid": true, "functions": [{"expr": "4*x-1", "label": "integrate to get dG", "color": "#16a34a"}]}
```

**Next:** test your grasp of the quantitative CADD methods.
