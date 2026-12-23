# Sensitivity and uncertainty analysis

Every model input carries uncertainty, and a prediction is only as
trustworthy as your understanding of how that uncertainty propagates.
Two related questions:

- **Sensitivity analysis** - *which* inputs matter? How much does the output
  change when an input changes? It tells you where to spend measurement
  effort and which parameters dominate the result.
- **Uncertainty analysis** - *how uncertain* is the output, given the
  uncertainty in the inputs? It produces a range or distribution around the
  prediction, not a single deceptively precise number.

A simple **local** sensitivity is a one-at-a-time finite difference - nudge
one parameter, hold the rest fixed, measure the response:

```text
Sensitivity of output y to parameter p:
  S = (dy/y) / (dp/p)      dimensionless relative sensitivity

  S near 0  : output barely responds to p (low priority)
  |S| large : output is dominated by p (measure it well)
```

Local methods miss interactions and nonlinearity, so **global** methods
sample the whole input space. The workhorse is **Monte Carlo**: draw each
uncertain input from its probability distribution, run the model, and repeat
thousands of times to build the output distribution.

```python
import numpy as np

rng = np.random.default_rng(42)
n = 10000
# uncertain inputs sampled from distributions
kd = rng.normal(0.30, 0.05, n)   # deoxygenation rate, /d
L0 = rng.normal(20.0, 3.0, n)    # initial BOD, mg/L
t = 2.0                          # travel time, days

L = L0 * np.exp(-kd * t)         # BOD remaining, run per sample
print("mean:", round(L.mean(), 2),
      "  95% interval:", np.round(np.percentile(L, [2.5, 97.5]), 2))
```

Variance-based methods like **Sobol indices** go further, attributing the
output variance to each input and their interactions. The deliverable is
always the same: a prediction reported **with** its uncertainty (a
confidence or credible interval), which is what a regulator or decision
maker actually needs.

```mermaid
graph TD
    INPUTS["Uncertain inputs with distributions"] --> SENS["Sensitivity which inputs matter"]
    INPUTS --> MC["Monte Carlo sampling"]
    MC --> RUNS["Thousands of model runs"]
    RUNS --> DIST["Output distribution"]
    DIST --> INTERVAL["Confidence interval"]
    SENS --> PRIORITY["Prioritize data collection"]
```

Remember: sensitivity ranks the inputs, uncertainty quantifies the output
spread, and Monte Carlo is the general engine - never report a single number
as if it had no uncertainty.
