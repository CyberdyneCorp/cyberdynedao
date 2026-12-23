
# Bayesian optimization for expensive designs

When each design evaluation is very expensive (a coupled CFD-FEA solve, a
prototype test), you cannot afford hundreds of trials. **Bayesian optimization
(BO)** is built for this: it maintains a probabilistic surrogate — usually a
**Gaussian process** — over the objective and chooses each next point to balance
*exploiting* good regions against *exploring* uncertain ones.

The chooser is an **acquisition function**. **Expected Improvement (EI)** over the
current best $f^*$ is

$$\mathrm{EI}(\mathbf{x}) = (f^* - \mu(\mathbf{x}))\,\Phi(z) + \sigma(\mathbf{x})\,\phi(z),
\qquad z = \frac{f^* - \mu(\mathbf{x})}{\sigma(\mathbf{x})},$$

with $\mu,\sigma$ the GP mean and standard deviation. BO typically reaches a good
optimum in far fewer evaluations than random or grid search:

```plot
{"title": "Best objective found vs evaluations: Bayesian vs random search", "xLabel": "evaluations", "yLabel": "objective gap to optimum", "xRange": [0, 20], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.35*x)", "label": "Bayesian optimization", "color": "#16a34a"}, {"expr": "exp(-0.1*x)", "label": "random search", "color": "#dc2626"}]}
```

```python
import numpy as np
from scipy.stats import norm

def expected_improvement(mu, sigma, f_best, xi=0.01):
    # EI acquisition; pick the candidate that maximizes it
    sigma = np.maximum(sigma, 1e-9)
    z = (f_best - mu - xi) / sigma
    return (f_best - mu - xi) * norm.cdf(z) + sigma * norm.pdf(z)

# GP posterior at three candidate designs (mean, std); we minimize, best so far = 4.0
mu    = np.array([4.5, 3.8, 4.1])
sigma = np.array([0.2, 0.9, 0.5])
ei = expected_improvement(mu, sigma, f_best=4.0)
print("EI:", ei.round(4), "-> evaluate candidate", int(np.argmax(ei)))
```

```mermaid
flowchart LR
  DATA["Evaluated designs"] --> GP["Fit Gaussian process"]
  GP --> ACQ["Acquisition - Expected Improvement"]
  ACQ --> NEXT["Pick next design (explore vs exploit)"]
  NEXT --> EVAL["Expensive evaluation - CFD/FEA/test"]
  EVAL -->|"add to data"| GP
  GP --> BEST["Optimum within budget"]
```

**Next:** treating CAD construction as a sequential decision problem.
