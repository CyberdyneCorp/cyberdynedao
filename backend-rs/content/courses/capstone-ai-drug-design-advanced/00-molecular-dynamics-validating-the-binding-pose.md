# Molecular dynamics: validating the binding pose

A docking pose is a static snapshot; proteins move. **Molecular dynamics (MD)**
simulates the protein-ligand complex over time by integrating Newton's equations
under a **force field** (AMBER, CHARMM, OPLS), revealing whether the predicted
binding mode is *stable* once water and thermal motion are present.

The standard stability readout is the **RMSD** of the ligand from its docked
pose over the trajectory; a pose that drifts away was likely an artifact, while
one that fluctuates around a low value is plausible. Tools: **GROMACS**,
**OpenMM**, **AMBER**.

```plot
{"title": "Ligand RMSD: stable pose settles to a plateau", "xLabel": "simulation time (ns)", "yLabel": "RMSD (norm.)", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-exp(-0.6*x)", "label": "stable pose", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Complex[Docked complex] --> Prep[Solvate + parametrize]
  Prep --> Eq[Equilibrate]
  Eq --> Prod[Production MD]
  Prod --> Ana[RMSD / contacts / stability]
```

MD is expensive, so it is reserved for the handful of top candidates — a
deeper, costlier "test" in the loop that filters out poses docking got wrong.

**Next:** quantifying affinity with free-energy methods.
