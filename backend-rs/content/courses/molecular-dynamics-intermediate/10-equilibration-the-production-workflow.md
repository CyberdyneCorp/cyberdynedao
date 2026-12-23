
# Equilibration & the production workflow

A reliable MD study follows a staged **protocol**, not a single run. The typical
pipeline is: build and parameterise the system; **solvate** and add ions;
**energy-minimise** to remove bad contacts (steepest descent); **heat** gradually
to the target temperature under NVT with position restraints on the solute;
**equilibrate** density under NPT; release restraints; then run **production** MD
for analysis.

Skipping equilibration corrupts results — properties measured before the system
relaxes are meaningless. **Convergence checks** include energy and temperature
stability, RMSD plateauing, and density settling. Restraints on heavy atoms during
heating prevent the structure from distorting while solvent and velocities relax.
Frame-saving frequency trades disk for time resolution; observables are averaged
only over the **production** segment.

Potential energy falls steeply during minimisation, then levels off — the cue to
move to heating:

```plot
{"title": "Energy minimisation before dynamics", "xLabel": "minimisation step (x100)", "yLabel": "potential energy (relative)", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "9*exp(-0.8*x) + 0.5", "label": "U decreasing to a plateau", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  BUILD["Build & parameterise"] --> SOLV["Solvate + ions"]
  SOLV --> MIN["Minimise"]
  MIN --> HEAT["Heat (NVT, restraints)"]
  HEAT --> EQ["Equilibrate (NPT)"]
  EQ --> PROD["Production MD -> analysis"]
```

**Next:** check your understanding of production MD methods.
