
# Computational statics: matrix methods & optimization

Modern statics is done at scale by the **direct stiffness method**, the backbone
of finite-element analysis. Each truss bar contributes a $4\times4$ element
stiffness $\mathbf{k} = \frac{EA}{L}\,\mathbf{T}$ in global coordinates; these
assemble into a global $\mathbf{K}$, and the structure is solved from
$\mathbf{K}\,\mathbf{u} = \mathbf{f}$ after applying boundary conditions.

```mermaid
flowchart LR
  A["Element stiffness k_e"] --> B["Assemble global K"]
  B --> C["Apply boundary conditions"]
  C --> D["Solve K u = f for displacements"]
  D --> E["Recover member forces & stresses"]
```

A single bar's contribution and a reduced solve:

```python
import numpy as np

def bar_k(E, A, L, c, s):
    k = E*A/L
    T = np.array([[c*c, c*s, -c*c, -c*s],
                  [c*s, s*s, -c*s, -s*s],
                  [-c*c, -c*s, c*c, c*s],
                  [-c*s, -s*s, c*s, s*s]])
    return k*T

K = bar_k(2.1e11, 1e-4, 2.0, 1.0, 0.0)     # horizontal steel bar
free = [2, 3]                               # free DOFs at the loaded node
Kff = K[np.ix_(free, free)]
f = np.array([0.0, -1000.0])                # 1 kN downward
u = np.linalg.solve(Kff, f)
print("Free displacements (m):", u)
```

**Design optimization** closes the loop: minimize structural mass subject to
stress and displacement limits, e.g. with `scipy.optimize` or topology
optimization (SIMP). Gradient-based optimizers converge geometrically — objective
decay looks like an exponential:

```plot
{"title": "Truss-mass optimization convergence", "xLabel": "iteration", "yLabel": "normalized mass above optimum", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "convergence", "color": "#16a34a"}]}
```

```python
from scipy.optimize import minimize
import numpy as np
# Minimize bar volume sum(A*L) s.t. stress |P/A| <= sigma_allow.
L = np.array([2.0, 2.5, 3.0]); P = np.array([8e3, 5e3, 6e3]); sa = 150e6
obj = lambda A: float(A @ L)
cons = [{"type": "ineq", "fun": lambda A, i=i: sa - P[i]/A[i]} for i in range(3)]
res = minimize(obj, x0=np.full(3, 1e-3), constraints=cons,
               bounds=[(1e-5, 1e-2)]*3)
print("Optimal areas (mm^2):", np.round(res.x*1e6, 1))
```

**Next:** prove your mastery of applied and computational statics.
