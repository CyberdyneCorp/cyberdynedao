
# Design optimization

Machine design is a constrained optimization: minimise an **objective** (mass,
cost) over **design variables** (diameters, thicknesses) subject to
**constraints** (stress, deflection, fatigue, geometry). Formally:

$$\min_{\mathbf{x}} f(\mathbf{x}) \quad \text{s.t.}\quad
g_i(\mathbf{x}) \le 0,\ \ \mathbf{x}_L \le \mathbf{x} \le \mathbf{x}_U.$$

For a minimum-mass beam or shaft, gradient-based solvers (SQP) converge quickly;
discrete or multimodal problems use genetic algorithms or particle swarm.

```python
import numpy as np
from scipy.optimize import minimize

# Minimize mass of a cantilever (proportional to b*h) s.t. bending stress <= allow
L, P = 1.0, 2000.0          # m, N
sigma_allow = 150e6
def mass(x):
    b, h = x
    return b*h                 # proportional to volume per length
def stress_con(x):            # g <= 0
    b, h = x
    sigma = 6*P*L/(b*h**2)
    return sigma_allow - sigma  # >= 0 feasible
res = minimize(mass, [0.05, 0.10],
               constraints=[{"type": "ineq", "fun": stress_con}],
               bounds=[(0.01, 0.2), (0.01, 0.3)])
print(f"optimal b={res.x[0]*1e3:.1f} mm, h={res.x[1]*1e3:.1f} mm, area={res.fun*1e4:.2f} cm^2")
```

```plot
{"title": "Optimization convergence (objective vs iteration)", "xLabel": "iteration", "yLabel": "normalized objective", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "objective ~ exp(-0.4 k)", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  X["Design variables x"] --> AN["Analysis: stress, life"]
  AN --> OBJ["Objective + constraints"]
  OBJ --> OPT["Optimizer step"]
  OPT -->|"not converged"| X
  OPT --> R["Optimal lightweight design"]
```

**Topology optimization** (SIMP) extends this to grow material only where load
flows, enabling generative, additively manufactured parts.

**Next:** keeping the design alive — digital twins and ML.
