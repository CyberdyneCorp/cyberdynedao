
# Conformational search and sampling

A flexible molecule has many minima — **conformers** — differing in torsion angles.
Because minimization only reaches the nearest well, finding the relevant low-energy
conformers needs a deliberate **conformational search**. The number of conformers
explodes combinatorially: with $m$ rotatable bonds and roughly $k$ states each, there
are about $k^m$ candidates.

Common strategies: **systematic search** rotates each torsion through a grid (exact
but exponential); **stochastic / Monte Carlo** randomly perturbs torsions and accepts
moves by an energy criterion; **distance-geometry** (used by **RDKit's ETKDG**)
generates 3D embeddings from connectivity; and **genetic algorithms** evolve a
population of conformers. Each candidate is then minimized and **clustered** by RMSD
to remove duplicates.

```mermaid
flowchart LR
  MOL["Flexible molecule"] --> GEN["Generate candidates"]
  GEN --> SYS["Systematic grid"]
  GEN --> MC["Monte Carlo / stochastic"]
  GEN --> DG["Distance geometry (ETKDG)"]
  GEN --> GA["Genetic algorithm"]
  SYS --> MIN["Minimize + cluster by RMSD"]
  MC --> MIN
  DG --> MIN
  GA --> MIN
```

Search difficulty grows fast with flexibility. The conformer count rises
exponentially with the number of rotatable bonds, which is why exhaustive search
becomes infeasible quickly:

```plot
{"title": "Conformer count vs rotatable bonds", "xLabel": "rotatable bonds", "yLabel": "candidate conformers (relative)", "xRange": [0, 8], "yRange": [0, 100], "grid": true, "functions": [{"expr": "exp(0.6*x)", "label": "combinatorial explosion ~ k^m", "color": "#dc2626"}]}
```

**Next:** how energies translate into the populations we actually observe.
