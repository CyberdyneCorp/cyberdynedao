
# Topology optimization

**Topology optimization** is the most general structural design problem: instead of
sizing a fixed shape, it decides *where material should exist at all* inside a design
domain. The domain is discretised into finite elements, each given a density
variable $\rho_e \in [0,1]$; the optimizer drives densities toward solid (1) or void
(0) to minimize **compliance** (maximize stiffness) under a material-volume budget:

$$\min_{\boldsymbol{\rho}}\; \mathbf{f}^\top\mathbf{u}(\boldsymbol{\rho})
\quad \text{s.t.}\quad \mathbf{K}(\boldsymbol{\rho})\mathbf{u}=\mathbf{f},\;
\sum_e \rho_e v_e \le V^\*.$$

The **SIMP** scheme (Solid Isotropic Material with Penalization) makes intermediate
densities inefficient via $E_e = \rho_e^{p} E_0$ with $p\approx 3$, pushing the
result to crisp solid/void. A **sensitivity filter** prevents checkerboarding and
mesh dependence. The output is the organic, load-path-following geometry now
ubiquitous in additive-manufactured brackets and aerospace parts.

```mermaid
flowchart LR
  D["Design domain + loads/BCs"] --> FE["FE analysis: K u = f"]
  FE --> SE["Sensitivity dC/drho (adjoint)"]
  SE --> FI["Density filter"]
  FI --> UP["Update densities (OC / MMA)"]
  UP --> FE
  UP --> R["Solid/void layout"]
```

```python
import numpy as np
# Optimality-criteria density update (core of the classic 99-line code)
def oc_update(rho, dC, vol_frac, move=0.2, eta=0.5):
    l1, l2 = 1e-9, 1e9
    while (l2 - l1) / (l1 + l2) > 1e-3:
        lmid = 0.5 * (l1 + l2)
        rho_new = np.clip(rho * (-dC / lmid)**eta,
                          np.maximum(0.0, rho - move),
                          np.minimum(1.0, rho + move))
        if rho_new.mean() > vol_frac:    # bisection on the volume constraint
            l1 = lmid
        else:
            l2 = lmid
    return rho_new
```

```plot
{"title": "SIMP penalization pushes densities to 0 or 1", "xLabel": "density rho", "yLabel": "stiffness fraction E/E0", "xRange": [0, 1], "yRange": [0, 1], "grid": true, "functions": [{"expr": "x^3", "label": "E/E0 = rho^3 (p=3)", "color": "#2563eb"}, {"expr": "x", "label": "linear (no penalty)", "color": "#dc2626"}]}
```

**Next:** computing the gradients that drive all of this — adjoints and autodiff.
