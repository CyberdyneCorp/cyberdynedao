
# Optimization algorithms for design

Design optimization minimizes an objective subject to constraints:

$$\min_{\mathbf{x}}\; f(\mathbf{x}) \quad \text{s.t.}\quad g_j(\mathbf{x}) \le 0,\;
\; \mathbf{x}_{\text{lo}} \le \mathbf{x} \le \mathbf{x}_{\text{hi}}.$$

**Gradient-based** methods (SQP, interior-point) converge fast on smooth,
unimodal problems and scale to many variables, using $\nabla f$ from adjoint or
finite differences. **Gradient-free / global** methods — genetic algorithms,
particle swarm, simulated annealing, Bayesian optimization — handle noisy,
multimodal, black-box responses but need more evaluations. Convergence speed is
the practical divide:

```plot
{"title": "Convergence: gradient-based vs global optimizer", "xLabel": "function evaluations", "yLabel": "objective gap to optimum", "xRange": [0, 12], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.6*x)", "label": "gradient-based (fast, local)", "color": "#2563eb"}, {"expr": "exp(-0.2*x)", "label": "global (slower, robust)", "color": "#dc2626"}]}
```

```python
import numpy as np
from scipy.optimize import minimize

# Constrained design: minimize mass, keep peak stress <= 120 MPa
def mass(x):    return 0.8*x[0] + 0.3*x[1]          # thickness, rib height
def stress(x):  return 200.0 / (x[0]*x[1])          # solver proxy

cons = [{"type": "ineq", "fun": lambda x: 120.0 - stress(x)}]
bnds = [(2.0, 6.0), (5.0, 15.0)]
res = minimize(mass, x0=[4.0, 10.0], method="SLSQP", bounds=bnds, constraints=cons)
print(res.x.round(2), round(mass(res.x), 2), round(stress(res.x), 1))
```

```mermaid
flowchart LR
  PROB["min f(x) s.t. g(x)<=0"] --> SMOOTH{"Smooth + unimodal?"}
  SMOOTH -->|"yes"| GRAD["Gradient - SQP / interior-point"]
  SMOOTH -->|"no, multimodal/noisy"| GLOB["Global - GA / PSO / Bayesian"]
  GRAD --> X["Optimal x*"]
  GLOB --> X
```

In practice, couple a **global** search over a **surrogate** to find the basin,
then polish with a **gradient** step on the true model — the best of both.

**Next:** letting the algorithm invent the geometry with topology optimization.
