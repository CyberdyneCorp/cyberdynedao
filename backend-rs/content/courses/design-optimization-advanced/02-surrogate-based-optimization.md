
# Surrogate-based optimization

When one objective evaluation is a multi-hour CFD or FEA run, you cannot afford the
thousands of calls a GA wants. **Surrogate-based optimization** builds a cheap
mathematical *model* of the expensive response from a handful of carefully chosen
samples, then optimizes the model — refining it where it matters.

The workflow: choose an initial **design of experiments** (Latin hypercube),
evaluate the true (expensive) function there, fit a **surrogate** (polynomial
response surface, radial basis function, or Kriging/Gaussian process), then use an
**infill criterion** to pick the next true evaluation, and repeat.

```mermaid
flowchart LR
  DOE["Latin-hypercube DOE"] --> EV["Run expensive sims"]
  EV --> FIT["Fit surrogate model"]
  FIT --> INF["Infill: where to sample next?"]
  INF --> EV2["Evaluate one new point"]
  EV2 --> FIT
  FIT --> OPT["Optimum on surrogate"]
```

```python
import numpy as np
from scipy.interpolate import Rbf            # radial-basis surrogate

# Expensive truth, sampled at a few points; fit a cheap surrogate.
truth   = lambda x: (x-2.0)**2 + 0.3*np.sin(6*x)
xs      = np.linspace(0, 4, 6)               # design of experiments
model   = Rbf(xs, truth(xs), function="multiquadric")
grid    = np.linspace(0, 4, 400)
x_star  = grid[np.argmin(model(grid))]       # optimize the surrogate
print(x_star, model(x_star))
```

```plot
{"title": "Surrogate model approximating an expensive response", "xLabel": "x", "yLabel": "response", "xRange": [0, 4], "yRange": [-1, 5], "grid": true, "functions": [{"expr": "(x-2)^2 + 0.3*sin(6*x)", "label": "true response", "color": "#dc2626"}, {"expr": "(x-2)^2", "label": "smooth surrogate", "color": "#2563eb"}]}
```

**Next:** spending samples intelligently with Bayesian optimization.
