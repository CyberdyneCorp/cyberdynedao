
# Reliability-based design

A deterministic factor of safety hides scatter. In **reliability-based design**,
load **stress** $S$ and **strength** $\Sigma$ are random variables, and failure is
the event $\Sigma < S$. The overlap of their distributions is the **stress-strength
interference**. For normal variables the **reliability** comes from the safety
margin and the coupled standard deviation:

$$z = \frac{\mu_\Sigma - \mu_S}{\sqrt{\sigma_\Sigma^2 + \sigma_S^2}}, \qquad
R = \Phi(z),$$

where $\Phi$ is the standard normal CDF and $z$ is the **reliability index**
$\beta$. A small overlap (large $\beta$) gives high reliability; reducing scatter
(better material control, tighter tolerances) is often cheaper than adding mass.

```python
import numpy as np
from scipy.stats import norm

mu_str, sd_str = 400.0, 30.0     # MPa strength
mu_str_load = 250.0
mu_S, sd_S = mu_str_load, 25.0   # MPa load stress
beta = (mu_str - mu_S)/np.hypot(sd_str, sd_S)
R = norm.cdf(beta)
print(f"reliability index beta = {beta:.2f}, reliability R = {R:.5f}")
print(f"probability of failure = {1-R:.2e}")
```

```plot
{"title": "Reliability vs safety margin (reliability index beta)", "xLabel": "reliability index beta", "yLabel": "reliability R", "xRange": [0, 4], "yRange": [0.5, 1], "grid": true, "functions": [{"expr": "0.5 + 0.5*(1 - exp(-0.7*x))", "label": "R = Phi(beta) (schematic)", "color": "#2563eb"}]}
```

This underpins FORM/SORM methods and reliability-based design optimization
(RBDO), where target $\beta$ becomes a constraint.

**Next:** automating the trade-offs — design optimization.
