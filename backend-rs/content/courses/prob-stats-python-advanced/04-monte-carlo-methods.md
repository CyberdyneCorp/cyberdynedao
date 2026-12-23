\
# Monte Carlo methods

**Monte Carlo** methods answer hard questions by **simulating randomness** and
averaging. If you can sample it, you can estimate it.

**Estimate $\pi$** by throwing random darts at a unit square and counting how
many land inside the quarter circle (area $\pi/4$):

```python
import numpy as np

rng = np.random.default_rng(0)
N = 1_000_000
x = rng.random(N)
y = rng.random(N)
inside = (x**2 + y**2) <= 1.0          # boolean mask
pi_est = 4 * inside.mean()             # fraction inside × 4
print(pi_est)                          # ≈ 3.1416
```

**Estimate an integral** $\int_0^1 e^{-x^2}\,dx$ as the average of the
integrand at random points (the law of large numbers in action):

```python
u = rng.random(500_000)
integral = np.exp(-u**2).mean()        # ≈ 0.7468
```

**Estimate risk / a tail probability** — e.g. the chance a portfolio loses more
than a threshold, by simulating many scenarios:

```python
returns = rng.normal(loc=0.01, scale=0.05, size=200_000)   # daily returns
prob_loss = (returns < -0.05).mean()   # P(loss worse than 5%)
value_at_risk = np.percentile(returns, 5)   # 5% Value-at-Risk
```

Monte Carlo error falls as $1/\sqrt{N}$ — like every sample estimate, four times
the simulations halves the error:

```plot
{"title": "Monte Carlo error shrinks like 1/√N", "xLabel": "simulations N", "yLabel": "estimation error", "xRange": [1, 1000], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(x)", "label": "error ∝ 1/√N", "color": "#2563eb"}], "points": [{"x": 100, "y": 0.1, "label": "N=100 → 0.10", "color": "#dc2626", "size": 6}, {"x": 400, "y": 0.05, "label": "N=400 → 0.05", "color": "#16a34a", "size": 6}]}
```

```mermaid
flowchart LR
    A[Define a random model] --> B[Sample N scenarios]
    B --> C[Compute the quantity per scenario]
    C --> D[Average → estimate]
    D --> E[Error ∝ 1/√N]
```

**Next:** statistics in many dimensions at once.
