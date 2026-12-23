
# Large-scale 3D and multiphysics design

Industrial parts live in 3D with $10^7$–$10^8$ elements, so the bottleneck is the
**linear solve** $\mathbf{K}\mathbf{u}=\mathbf{F}$ each iteration. Direct factorisation
becomes infeasible; the field standard is **matrix-free PCG** (preconditioned
conjugate gradient) with **geometric multigrid** preconditioning, run on distributed
MPI clusters or GPUs. This is what enables the famous billion-element aircraft-wing
designs.

The objective also broadens beyond stiffness: **multiphysics** problems couple
elasticity with heat conduction, fluid flow (Stokes/Navier–Stokes channels),
electromagnetics or compliant-mechanism kinematics. Each adds its own state
equation and adjoint, but the SIMP/density + adjoint + filter + MMA scaffold stays
the same.

```python
import numpy as np
from scipy.sparse.linalg import cg

def solve_pcg(K, F, M_inv, tol=1e-8):
    # matrix-free conjugate gradient with a (multigrid) preconditioner M_inv
    u, info = cg(K, F, rtol=tol, M=M_inv)
    return u, info
```

```plot
{"title": "Multigrid PCG: residual vs iteration", "xLabel": "CG iteration", "yLabel": "log10 relative residual", "xRange": [0, 12], "yRange": [-8, 0], "grid": true, "functions": [{"expr": "-0.7*x", "label": "linear convergence", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  D3["3D mesh, 10^7 elements"] --> MF["Matrix-free PCG"]
  MF --> MG["Geometric multigrid precond."]
  MG --> MP["Couple physics: thermal / fluid / EM"]
```

**Next:** machine learning surrogates and generative design.
