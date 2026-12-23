
# Penalty and SQP methods

How do solvers actually enforce constraints? **Penalty methods** add a cost for
violations, turning a constrained problem into a sequence of unconstrained ones:

$$\phi(\mathbf{x}, r) = f(\mathbf{x}) + r \sum_i \max(0, g_i)^2 +
r \sum_j h_j^2.$$

As the penalty weight $r$ grows, the minimizer of $\phi$ approaches the true
constrained optimum, but large $r$ makes the problem ill-conditioned.
**Interior-point** (barrier) methods instead add a term that blows up *inside* the
feasible region near the boundary, keeping iterates feasible.

**Sequential Quadratic Programming (SQP)** is the gold standard for smooth
nonlinear problems: at each step it models the objective as a quadratic and the
constraints as linear, solves that QP for a search direction, then line-searches.
It honours the KKT conditions directly and converges fast.

```python
import numpy as np
from scipy.optimize import minimize

# Min f = (x-2)^2 + (y-1)^2  s.t.  x^2 + y^2 <= 1  (unit disk)
f    = lambda v: (v[0]-2)**2 + (v[1]-1)**2
con  = {"type": "ineq", "fun": lambda v: 1 - v[0]**2 - v[1]**2}   # g <= 0
res  = minimize(f, [0.0, 0.0], method="SLSQP", constraints=[con])
print(res.x, res.fun)   # optimum on the circle boundary (active constraint)
```

A penalized objective shows the violation cost rising steeply outside the feasible
range.

```plot
{"title": "Quadratic penalty for constraint x <= 1", "xLabel": "x", "yLabel": "penalty term", "xRange": [0, 3], "yRange": [0, 4], "grid": true, "functions": [{"expr": "(x>1)*(x-1)^2", "label": "r * max(0, x-1)^2", "color": "#dc2626"}]}
```

**Next:** when there are no gradients — genetic algorithms.
