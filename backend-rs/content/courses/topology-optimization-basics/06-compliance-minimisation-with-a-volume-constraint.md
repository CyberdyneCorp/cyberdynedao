
# Compliance minimisation with a volume constraint

The canonical topology problem is **minimum compliance** (maximum stiffness) at a
fixed material budget. With densities $\boldsymbol{\rho}$ as variables:

$$\min_{\boldsymbol{\rho}}\; c(\boldsymbol{\rho}) = \mathbf{u}^\top \mathbf{K}(\boldsymbol{\rho})\,\mathbf{u}$$

subject to the equilibrium $\mathbf{K}(\boldsymbol{\rho})\,\mathbf{u}=\mathbf{F}$,
the volume constraint $\sum_e \rho_e v_e \le V_f\,V_0$, and bounds
$0 \le \rho_e \le 1$.

Compliance is the work done by the external load; minimising it makes the
structure stiff. The volume constraint is what forces *choices* — without it the
optimum is trivially the full domain.

```plot
{"title": "Typical compliance convergence", "xLabel": "iteration", "yLabel": "compliance (normalised)", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.15 + 0.85*exp(-0.4*x)", "label": "c decreases then plateaus", "color": "#2563eb"}]}
```

A minimal NumPy sketch of one objective evaluation:

```python
import numpy as np

def compliance(rho, K_of, F, p=3.0, Emin=1e-9, E0=1.0):
    K = K_of(Emin + rho**p * (E0 - Emin))  # assemble global stiffness
    u = np.linalg.solve(K, F)              # equilibrium K u = F
    c = float(F @ u)                       # = u^T K u
    return c, u
```

```mermaid
flowchart LR
  A["Assemble K(rho)"] --> B["Solve K u = F"]
  B --> C["Compute compliance c = uT K u"]
  C --> D["Check volume <= Vf"]
```

**Next:** why raw results checkerboard, and what filtering does.
