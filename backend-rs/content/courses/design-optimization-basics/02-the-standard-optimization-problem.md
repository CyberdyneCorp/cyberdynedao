
# The standard optimization problem

Almost every method expects the problem in one canonical form. We **minimize** an
objective $f(\mathbf{x})$ over the design vector $\mathbf{x}\in\mathbb{R}^n$
subject to inequality and equality constraints:

$$\min_{\mathbf{x}} f(\mathbf{x}) \quad \text{s.t.}\quad
g_i(\mathbf{x}) \le 0,\; i=1\dots m, \quad
h_j(\mathbf{x}) = 0,\; j=1\dots p, \quad
\mathbf{x}^L \le \mathbf{x} \le \mathbf{x}^U.$$

Conventions matter: maximizing $f$ is just minimizing $-f$, and a constraint
"$\sigma \le \sigma_{\text{allow}}$" becomes $g=\sigma-\sigma_{\text{allow}}\le 0$.
The **bounds** $\mathbf{x}^L,\mathbf{x}^U$ are side constraints that keep variables
physical (a thickness cannot be negative). **Scaling** variables and constraints to
similar magnitudes is essential — solvers struggle when a length in metres sits
next to a stress in pascals.

```python
import numpy as np
from scipy.optimize import minimize

# Minimize a weighted sum, subject to g(x) <= 0 and bounds.
def f(x):      return x[0]**2 + 2.0 * x[1]**2
def g(x):      return 1.0 - x[0] - x[1]          # x0 + x1 >= 1  ->  g <= 0

cons = ({"type": "ineq", "fun": lambda x: -g(x)},)   # SciPy wants fun >= 0
res = minimize(f, x0=np.array([0.5, 0.5]), bounds=[(0, None), (0, None)],
               constraints=cons, method="SLSQP")
print(res.x, res.fun)   # active constraint: x0 + x1 == 1
```

Get the formulation right and the solver choice becomes a detail; get it wrong and
no solver will save you.

**Next:** the feasible region those constraints carve out.
