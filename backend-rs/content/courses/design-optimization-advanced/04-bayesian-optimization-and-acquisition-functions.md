
# Bayesian optimization and acquisition functions

**Bayesian optimization (BO)** is the principled way to optimize an expensive,
black-box, possibly noisy function. It models the response with a **Gaussian
process (GP)** surrogate that predicts both a mean and an *uncertainty* at every
point, then uses an **acquisition function** to decide where to sample next —
balancing **exploitation** (sample where the mean is good) against **exploration**
(sample where uncertainty is high).

The most popular acquisition is **Expected Improvement (EI)**, which rewards points
likely to beat the best value seen so far. **Upper/Lower Confidence Bound** (mean
$\pm\,\kappa\sigma$) and **Probability of Improvement** are common alternatives.

```mermaid
flowchart LR
  D["Observed data"] --> GP["Fit Gaussian process (mean + variance)"]
  GP --> AQ["Maximize acquisition (e.g. EI)"]
  AQ --> X["Evaluate true f at chosen x"]
  X --> D
  GP --> R["Recommend best design"]
```

```python
import numpy as np
from scipy.stats import norm

def expected_improvement(mu, sigma, f_best, xi=0.01):
    # EI for minimization: improvement over current best f_best
    sigma = np.maximum(sigma, 1e-12)
    imp = f_best - mu - xi
    z = imp / sigma
    return imp * norm.cdf(z) + sigma * norm.pdf(z)
```

BO routinely finds good designs in tens of evaluations rather than thousands, which
is why it underpins modern automated design and machine-learning hyperparameter
tuning. The acquisition peaks where improvement is most likely — that is the next
point to simulate.

```plot
{"title": "Expected-improvement acquisition (peak = next sample)", "xLabel": "x", "yLabel": "acquisition", "xRange": [0, 6], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "exp(-(x-4)^2)", "label": "EI(x)", "color": "#16a34a"}]}
```

**Next:** designing for uncertainty — robust optimization.
