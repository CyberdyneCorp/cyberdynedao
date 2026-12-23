
# Topology optimization and design-driven FEM

The frontier of applied FEM is **inverse design**: let the analysis decide the
shape. **Topology optimization** distributes material in a domain to minimise
**compliance** (maximise stiffness) for a fixed mass. The **SIMP** (Solid
Isotropic Material with Penalisation) method gives each element a density
$\rho_e \in [0,1]$ and penalises intermediate values so the result is nearly
black-and-white:

$$E_e(\rho_e) = \rho_e^{p}\,E_0, \qquad
\min_{\boldsymbol\rho}\; c = \mathbf{u}^{\mathsf T}\mathbf{K}\mathbf{u}
\;\; \text{s.t.}\;\; \textstyle\sum_e \rho_e v_e \le V^{*}.$$

Each iteration: FEM solve, **sensitivity analysis** $\partial c/\partial\rho_e =
-p\,\rho_e^{p-1}\mathbf{u}_e^{\mathsf T}\mathbf{k}_0\mathbf{u}_e$, a density-filter
to avoid checkerboarding, then an **optimality-criteria** update. The objective
falls monotonically and converges:

```plot
{"title": "Topology optimization: compliance vs iteration", "xLabel": "iteration", "yLabel": "normalized compliance", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "compliance ~ exp(-0.4 k)", "color": "#16a34a"}]}
```

```python
import numpy as np

# One SIMP sensitivity + optimality-criteria density update (schematic)
p, vol_frac = 3.0, 0.4
rho = np.full(8, vol_frac)
Ue2 = np.array([2.1, 0.4, 1.8, 0.2, 1.5, 0.3, 0.9, 0.1])   # u_e^T k0 u_e per element
dc = -p * rho ** (p - 1) * Ue2                              # compliance sensitivity
lam = 0.5                                                   # Lagrange multiplier (bisected in practice)
rho_new = np.clip(rho * np.sqrt(-dc / lam), 0.001, 1.0)
rho_new *= vol_frac * len(rho) / rho_new.sum()             # enforce volume
print("updated densities:", np.round(rho_new, 3))
```

```mermaid
flowchart LR
  DOM["Design domain + loads"] --> FEA["FEM solve K u = F"]
  FEA --> SENS["Sensitivity dc/d rho"]
  SENS --> FILT["Density filter"]
  FILT --> UPD["OC / MMA density update"]
  UPD -->|"not converged"| FEA
  UPD --> OUT["Optimized, lightweight design"]
```

Coupled with **additive manufacturing**, topology-optimized parts are now
flight- and production-ready; commercial tools (Altair OptiStruct, ANSYS, nTop)
and open-source (`topopt`, `ToOptiX`) implement these algorithms.

**Next:** you have completed the Finite Element Analysis track.
