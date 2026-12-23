\
# Bayesian inference basics

**Bayesian inference** keeps a whole *distribution* of belief and updates it
with data via Bayes' rule:

$$\underbrace{P(\theta\mid \text{data})}_{\text{posterior}} \;\propto\;
\underbrace{P(\text{data}\mid\theta)}_{\text{likelihood}}\;
\underbrace{P(\theta)}_{\text{prior}}.$$

For estimating a probability $p$ (a coin's bias, a conversion rate) the
**Beta** distribution is *conjugate* to the **Binomial** likelihood: a
$\text{Beta}(\alpha, \beta)$ prior, after observing $h$ successes and $t$
failures, becomes a $\text{Beta}(\alpha + h,\ \beta + t)$ posterior — no
integration needed.

```python
import numpy as np
from scipy import stats

# Prior belief about a conversion rate: Beta(2, 2) — symmetric, mild.
alpha0, beta0 = 2, 2

# Observed data: 14 conversions out of 20 visitors.
heads, tails = 14, 6

# Conjugate update — the posterior is just Beta with bumped parameters.
alpha_post = alpha0 + heads
beta_post = beta0 + tails
post = stats.beta(alpha_post, beta_post)

post.mean()                         # posterior mean estimate of p
post.ppf([0.025, 0.975])            # 95% credible interval for p
post.pdf(np.linspace(0, 1, 5))      # posterior density at a few points
```

The prior is broad; the posterior is sharper and shifted toward the data. Adjust
the observed successes $h$ and failures $t$ and watch the posterior concentrate:

```plot
{"title": "Bayesian updating: Beta prior → posterior over a rate p", "xLabel": "p", "yLabel": "belief density", "xRange": [0, 1], "yRange": [0, 5], "controls": [{"name": "h", "range": [0, 30], "value": 14, "step": 1, "label": "successes h"}, {"name": "t", "range": [0, 30], "value": 6, "step": 1, "label": "failures t"}], "functions": [{"expr": "x^(2-1)*(1-x)^(2-1)", "label": "prior Beta(2,2)", "color": "#94a3b8"}, {"expr": "x^(2+h-1)*(1-x)^(2+t-1)", "label": "posterior (unnormalised)", "color": "#2563eb"}]}
```

> A **credible interval** ("95% probability the rate is in here") is the answer
> people actually want — unlike a frequentist confidence interval. Bayesian
> methods shine with small data and real prior knowledge.

```mermaid
flowchart LR
    P[Prior Beta α, β] --> U[Observe h successes, t failures]
    U --> Q[Posterior Beta α+h, β+t]
    Q --> R[Mean estimate & credible interval]
```

**Next:** when there is no neat formula — the bootstrap.
