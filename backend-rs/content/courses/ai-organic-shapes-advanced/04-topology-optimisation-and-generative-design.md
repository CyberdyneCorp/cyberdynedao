
# Topology optimisation and generative design

Where diffusion models learn shape from data, **topology optimisation (TO)** and
**generative design** *derive* organic shape from physics: find the material
layout that minimises **compliance** (maximises stiffness) for a mass budget.
The result is the bone-like, branching geometry AM loves. The **SIMP** method
gives each element a density $x_e\in[0,1]$ with penalised stiffness:

$$E_e(x_e)=E_{min}+x_e^{\,p}(E_0-E_{min}),\quad p\approx 3,$$

minimising $c=\mathbf{U}^\top\mathbf{K}\mathbf{U}$ s.t. $\sum x_e v_e\le V^*$.
**Generative design** wraps many such solves (varied loads, seeds, even different
synthesis methods) and presents a Pareto set of candidates.

```mermaid
flowchart LR
  INIT["Initialise densities x_e"] --> FEA["FE solve K U = F"]
  FEA --> SENS["Compliance + sensitivities dc/dx"]
  SENS --> FILT["Density filter (avoid checkerboard)"]
  FILT --> UPD["Optimality-criteria update"]
  UPD --> CONV{"Converged?"}
  CONV -- no --> FEA
  CONV -- yes --> ORG["Organic, minimal-mass layout"]
```

```python
import numpy as np

def oc_update(x, dc, volfrac, move=0.2):
    # Optimality-criteria density update for SIMP topology optimisation.
    l1, l2 = 1e-9, 1e9
    while (l2 - l1) / (l1 + l2) > 1e-3:
        lmid = 0.5 * (l1 + l2)
        xnew = np.clip(x * np.sqrt(-dc / lmid), x - move, x + move)
        xnew = np.clip(xnew, 0.0, 1.0)
        l1, l2 = (lmid, l2) if xnew.mean() > volfrac else (l1, lmid)
    return xnew
```

Compliance falls steeply over iterations toward a stiff optimum:

```plot
{"title": "Topology-optimisation convergence", "xLabel": "iteration", "yLabel": "normalized compliance", "xRange": [0, 25], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)+0.15", "label": "compliance decreases to optimum", "color": "#16a34a"}]}
```

Modern practice blends both worlds: TO for the load-bearing skeleton, learned
generative priors or lattices for infill, all under **AM-aware** filters
(overhang, minimum member size) so the output prints.

**Next:** making generated organic shapes manufacturable.
