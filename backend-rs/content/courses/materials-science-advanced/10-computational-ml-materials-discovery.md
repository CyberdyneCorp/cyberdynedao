
# Computational & ML materials discovery

The state of the art designs materials **in silico** before any furnace runs,
spanning length scales — the **ICME** (Integrated Computational Materials
Engineering) vision.

- **DFT (density functional theory)** — quantum, ab-initio properties (elastic
  constants, formation energies) from electronic structure.
- **MD (molecular dynamics)** — atomistic dynamics, defects, diffusion.
- **CALPHAD** — thermodynamic phase-diagram modelling for multicomponent alloys.
- **Phase-field / FEM** — microstructure evolution and part-scale behaviour.

```mermaid
flowchart LR
  DFT["DFT / MD (atomic)"] --> CAL["CALPHAD (phases)"]
  CAL --> PF["Phase-field (microstructure)"]
  PF --> FEM["FEM / crystal plasticity (part)"]
  FEM --> PERF["Performance prediction"]
```

The new layer is **machine learning**: train a **surrogate model** on simulated
or measured data, then screen millions of candidates fast, and close the loop with
**Bayesian optimisation / active learning** to choose the next experiment. The
payoff is rapid convergence to an optimum with few costly evaluations:

```plot
{"title": "Active-learning convergence: error vs iterations", "xLabel": "design iteration", "yLabel": "property error (rel.)", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "error ~ exp(-0.4 * iter)", "color": "#16a34a"}]}
```

A minimal property-prediction surrogate over a composition feature set:

```python
import numpy as np
from sklearn.ensemble import RandomForestRegressor
# features: [%Cr, %Ni, %C, grain_size_um]; target: yield strength (MPa)
X = np.array([[18,8,0.08,30],[12,1,0.20,15],[0,0,0.40,10],[10,0,0.05,50]])
y = np.array([310., 450., 600., 280.])
model = RandomForestRegressor(n_estimators=200, random_state=0).fit(X, y)
cand = np.array([[14, 4, 0.15, 12]])          # a new candidate composition
print(f"predicted yield strength = {model.predict(cand)[0]:.0f} MPa")
# screen 1e6 such candidates, then run DFT/experiment only on the top few
```

This data-driven, multiscale loop — DFT/CALPHAD physics feeding ML surrogates and
optimisation — is how new alloys, batteries and high-entropy materials are now
discovered.

**Next:** test what you've learned.
