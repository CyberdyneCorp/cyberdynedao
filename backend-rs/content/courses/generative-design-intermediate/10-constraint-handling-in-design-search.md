
# Constraint handling in design search

Optimizers minimize objectives; constraints (stress limits, displacement caps,
volume budgets, manufacturing rules) must be *enforced*. Three common strategies:

- **Penalty method** — add a cost for violation, turning a constrained problem
  into an unconstrained one:
  $$\tilde{f}(\mathbf{x}) = f(\mathbf{x}) + \mu\sum_j \max(0, g_j(\mathbf{x}))^2.$$
  Simple, but the penalty weight $\mu$ must be tuned: too small ignores the
  constraint, too large distorts the search.
- **Lagrangian / KKT** — introduce multipliers and solve the stationarity
  conditions; the basis of gradient methods like SQP.
- **Feasibility rules** — in population methods (NSGA-II), prefer feasible over
  infeasible designs and rank infeasible ones by total violation.

As the penalty weight rises, constraint violation in the optimum shrinks toward
zero, at the cost of a stiffer, harder optimization landscape:

```plot
{"title": "Constraint violation at the optimum vs penalty weight", "xLabel": "penalty weight mu (relative)", "yLabel": "remaining violation", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "violation -> 0 as mu grows", "color": "#2563eb"}]}
```

```python
import numpy as np
from scipy.optimize import minimize

# Minimize mass with a stress constraint via a quadratic penalty
def mass(x):    return 0.8*x[0] + 0.3*x[1]          # thickness, rib height
def stress(x):  return 200.0 / (x[0]*x[1])          # solver proxy (MPa)

def penalized(x, mu=50.0):
    g = max(0.0, stress(x) - 120.0)                 # violation of stress <= 120
    return mass(x) + mu * g**2

res = minimize(penalized, x0=[4.0, 10.0], method="Nelder-Mead")
print(res.x.round(2), "mass", round(mass(res.x), 2), "stress", round(stress(res.x), 1))
```

```mermaid
flowchart LR
  PROB["min f(x) s.t. g(x) <= 0"] --> METH{"Method"}
  METH -->|"penalty"| PEN["f + mu * violation^2"]
  METH -->|"Lagrangian"| LAG["multipliers + KKT"]
  METH -->|"population"| FEAS["feasibility-first ranking"]
  PEN --> SOLVE["Optimize"]
  LAG --> SOLVE
  FEAS --> SOLVE
  SOLVE --> XSTAR["Feasible optimum x*"]
```

**Next:** check your understanding of design-space exploration methods.
