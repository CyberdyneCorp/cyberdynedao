
# Topology optimization with SIMP

The workhorse of generative geometry is **SIMP** — Solid Isotropic Material with
Penalization. The design region is meshed; each element $e$ gets a continuous
**density** $\rho_e \in [0,1]$ (the design variable). The optimizer minimizes
**compliance** (maximizes stiffness) under a volume budget $f$:

$$\min_{\boldsymbol{\rho}}\; C(\boldsymbol{\rho}) = \mathbf{U}^{\top}\mathbf{K}(\boldsymbol{\rho})\mathbf{U}
\quad \text{s.t.}\quad \frac{V(\boldsymbol{\rho})}{V_0} \le f,\;\; 0 < \rho_{\min} \le \rho_e \le 1.$$

To force densities toward solid (1) or void (0) rather than grey mush, each
element's stiffness is **penalized**:

$$E_e(\rho_e) = E_{\min} + \rho_e^{\,p}\,(E_0 - E_{\min}), \qquad p \approx 3.$$

The exponent $p$ makes intermediate densities mechanically inefficient, so the
optimizer avoids them. Higher $p$ sharpens the black-and-white result:

```plot
{"title": "SIMP stiffness interpolation E(rho) for penalty p = 3", "xLabel": "element density rho", "yLabel": "normalized stiffness E/E0", "xRange": [0, 1], "yRange": [0, 1.05], "grid": true, "functions": [{"expr": "x^3", "label": "E ~ rho^3 (penalized)", "color": "#2563eb"}, {"expr": "x", "label": "E ~ rho (no penalty)", "color": "#dc2626"}]}
```

```python
import numpy as np

def simp_stiffness(rho, E0=70e3, Emin=1e-3, p=3):
    # SIMP-interpolated Young modulus per element (MPa)
    return Emin + rho**p * (E0 - Emin)

rho = np.array([0.0, 0.25, 0.5, 0.75, 1.0])
print((simp_stiffness(rho) / 70e3).round(3))   # [0. 0.016 0.125 0.422 1.]
```

```mermaid
flowchart LR
  MESH["Mesh design region"] --> RHO["Assign density rho_e to each element"]
  RHO --> KE["E_e = Emin + rho^p (E0 - Emin)"]
  KE --> FE["Assemble K, solve K U = F"]
  FE --> C["Compliance C = U^T K U"]
  C --> MIN["Minimize C s.t. volume <= f"]
```

The output is a near-binary density field — the optimized load path — that is
later smoothed into manufacturable geometry.

**Next:** the sensitivities that tell the optimizer which way to move.
