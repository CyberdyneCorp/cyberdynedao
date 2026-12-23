
# Turbulence modelling and CFD

Turbulence spans a vast range of eddy scales; the **Kolmogorov** cascade carries
energy from large eddies down to the dissipative microscale
$\eta = (\nu^3/\varepsilon)^{1/4}$. Resolving every scale (**DNS**) costs
$\sim\mathrm{Re}^{9/4}$ grid points — infeasible for most applications. So we
model.

- **RANS** (Reynolds-Averaged Navier-Stokes): solve the mean flow; model the
  **Reynolds stresses** via closures like $k$-$\varepsilon$ or $k$-$\omega$ SST.
  Cheap, the industry workhorse.
- **LES** (Large-Eddy Simulation): resolve large eddies, model the subgrid
  scales. More accurate, much costlier.
- **DNS**: resolve everything — research-only.

A finite-volume **CFD** solver discretises the domain, enforces conservation on
each cell, and couples pressure-velocity (SIMPLE/PISO). Verification (mesh
independence) and validation (against data) are mandatory.

```mermaid
flowchart LR
  G["Geometry + mesh"] --> D["Discretise NS (finite volume)"]
  D --> M["Turbulence model: RANS / LES / DNS"]
  M --> S["Solve + couple p-V (SIMPLE)"]
  S --> V["Verify mesh, validate vs data"]
```

```plot
{"title": "Cost vs accuracy: RANS, LES, DNS (schematic)", "xLabel": "relative accuracy", "yLabel": "log10 cost", "xRange": [0, 1], "yRange": [0, 9], "grid": true, "functions": [{"expr": "9*x^3", "label": "cost rises steeply toward DNS", "color": "#dc2626"}]}
```

```python
import numpy as np

# Order-of-magnitude DNS grid estimate: N ~ Re^(9/4)
for Re in (1e3, 1e4, 1e5):
    N = Re**2.25
    print(f"Re={Re:.0e} -> DNS points ~ {N:.1e}")
```

**Next:** optimise shapes with adjoint and machine-learning methods.
