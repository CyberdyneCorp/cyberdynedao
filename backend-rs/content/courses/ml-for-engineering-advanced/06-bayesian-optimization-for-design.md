
# Bayesian optimization for design

When each design evaluation is expensive (a wind-tunnel test, a full CFD run),
brute-force search is hopeless. **Bayesian optimization (BO)** builds a GP
surrogate of the objective and uses an **acquisition function** to pick the next
point that best balances **exploration** (high uncertainty) and **exploitation**
(good predicted value). A popular choice is **Expected Improvement (EI)**:

$$\text{EI}(\mathbf{x}) = \mathbb{E}\bigl[\max(0,\; f_{\text{best}} - f(\mathbf{x}))\bigr].$$

BO typically finds near-optimal designs in tens of evaluations, where grid search
needs thousands. Best-found value improves rapidly then plateaus:

```plot
{"title": "Best objective found vs evaluations", "xLabel": "evaluations", "yLabel": "best objective (minimise)", "xRange": [1, 30], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.2*x)", "label": "convergence", "color": "#16a34a"}]}
```

```mermaid
flowchart LR
  S["Initial samples"] --> G["Fit GP surrogate"]
  G --> A["Maximise acquisition (EI)"]
  A --> E["Evaluate expensive objective"]
  E --> G
  G --> R["Return best design"]
```

```python
from skopt import gp_minimize
res = gp_minimize(expensive_objective, dimensions=bounds,
                  acq_func="EI", n_calls=30, random_state=0)
print("best design:", res.x, " value:", res.fun)
```

**Next:** ML-accelerated solvers and hybrid pipelines.
