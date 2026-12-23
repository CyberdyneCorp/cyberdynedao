
# Computational and AI biophysics

Computation now sits beside experiment as a first-class tool. **Molecular
dynamics** (MD) integrates Newton's equations for every atom under a force field
(AMBER, CHARMM), with femtosecond timesteps; specialised hardware (Anton) and
GPU codes (GROMACS, OpenMM) reach microseconds to milliseconds, long enough to
watch folding and ligand binding. Free-energy methods (umbrella sampling,
metadynamics, FEP) extract $\Delta G$ for binding, central to drug design.

The deep-learning era reshaped the field. **AlphaFold2** (and AlphaFold3,
RoseTTAFold) predict protein structure from sequence at near-experimental
accuracy, solving a 50-year grand challenge; diffusion models like **RFdiffusion**
now *design* novel proteins. AI also accelerates MD via **machine-learned
potentials** that approach quantum accuracy at classical cost.

```mermaid
flowchart LR
  A[Sequence] --> B[AlphaFold / RoseTTAFold]
  B --> C[Predicted structure]
  C --> D[MD refinement & dynamics]
  D --> E[Free-energy / binding ΔG]
  E --> F[Drug & protein design]
  F --> G[Experimental validation]
  G --> B
```

```plot
{"title": "Accessible MD timescale over the years", "xLabel": "years (since 2005)", "yLabel": "log10 sim length (s)", "xRange": [0, 15], "yRange": [-9, -3], "grid": true, "functions": [{"expr": "-9+0.4*x", "label": "Moore-like growth in MD reach", "color": "#2563eb"}]}
```

Exponential growth in compute keeps pushing simulation toward biological
timescales.

**Next:** the final comprehensive quiz.
