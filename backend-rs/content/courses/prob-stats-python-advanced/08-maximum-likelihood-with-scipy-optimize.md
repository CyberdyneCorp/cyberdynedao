\
# Maximum likelihood with scipy.optimize

**Maximum likelihood estimation (MLE)** picks the parameters that make the
observed data most probable. We maximise the **log-likelihood**
$\ell(\theta) = \sum_i \log f(x_i \mid \theta)$ — equivalently, **minimise** the
*negative* log-likelihood with `scipy.optimize.minimize`.

```python
import numpy as np
from scipy import optimize, stats

rng = np.random.default_rng(0)
data = rng.normal(loc=3.0, scale=2.0, size=500)   # true μ=3, σ=2

def neg_log_likelihood(params, x):
    mu, sigma = params
    if sigma <= 0:                       # σ must be positive
        return np.inf
    # scipy gives the log-pdf directly; sum it and negate.
    return -np.sum(stats.norm.logpdf(x, loc=mu, scale=sigma))

result = optimize.minimize(
    neg_log_likelihood,
    x0=[0.0, 1.0],                       # initial guess for (μ, σ)
    args=(data,),
    method="Nelder-Mead",
)
mu_hat, sigma_hat = result.x
print(round(mu_hat, 3), round(sigma_hat, 3))   # ≈ sample mean and std
```

> **Sanity check.** For a Normal, the MLE of $\mu$ is exactly the sample mean and
> the MLE of $\sigma$ is the (population) sample standard deviation — the
> optimiser should land there.

MLE is not limited to Normals. Here it fits an **exponential** rate $\lambda$ to
waiting-time data:

```python
wait = rng.exponential(scale=1 / 0.7, size=400)   # true rate λ = 0.7

def neg_ll_exp(params, x):
    lam = params[0]
    if lam <= 0:
        return np.inf
    return -np.sum(stats.expon.logpdf(x, scale=1 / lam))

res = optimize.minimize(neg_ll_exp, x0=[1.0], args=(wait,), method="Nelder-Mead")
print(round(res.x[0], 3))               # ≈ 0.7  (MLE: λ̂ = 1 / mean)
```

The log-likelihood as a function of the candidate mean is a smooth hill; the
optimiser climbs to its peak — the MLE:

```plot
{"title": "Log-likelihood of μ: the optimiser finds the peak (MLE)", "xLabel": "candidate mean μ", "yLabel": "log-likelihood (shifted)", "xRange": [0, 6], "yRange": [-9, 0.5], "controls": [{"name": "mu", "range": [0, 6], "value": 1.5, "label": "candidate μ"}], "functions": [{"expr": "-(x-3)^2", "label": "ℓ(μ)", "color": "#2563eb"}], "points": [{"xExpr": "mu", "yExpr": "-(mu-3)^2", "color": "#dc2626", "size": 7}, {"x": 3, "y": 0, "label": "MLE μ̂ = 3", "color": "#16a34a", "size": 6}]}
```

```mermaid
flowchart LR
    A[Write the likelihood f x | θ] --> B[Take the log, sum over data]
    B --> C[Negate → loss to minimise]
    C --> D[scipy.optimize.minimize]
    D --> E[θ̂ = argmax likelihood]
```

**Next:** put it all together in one analysis.
