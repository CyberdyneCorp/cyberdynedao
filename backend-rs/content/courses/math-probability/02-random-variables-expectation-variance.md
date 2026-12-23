# Random variables: expectation & variance

A **random variable** $X$ assigns a number to each outcome (a die roll, a sensor
reading, tomorrow's demand). Its distribution is described by a **PMF** (discrete)
or **PDF** (continuous).

## Expectation — the mean

$$\mathbb{E}[X] = \sum_x x\,P(x) \quad\text{or}\quad \int x\,f(x)\,dx.$$

It's the long-run **average** — the balance point of the distribution. A fair die
has $\mathbb{E}[X] = 3.5$.

## Variance — the spread

$$\operatorname{Var}(X) = \mathbb{E}\big[(X-\mu)^2\big] = \mathbb{E}[X^2] - \mu^2, \qquad
\sigma = \sqrt{\operatorname{Var}(X)}.$$

The **standard deviation** $\sigma$ has the same units as $X$ and measures
typical distance from the mean. Drag the mean $\mu$ (where the bell sits) and the
spread $\sigma$ (how wide) — the markers show $\mu$ and the $\mu\pm\sigma$ band
that holds about 68% of the probability:

```plot
{"title": "Mean μ (centre) and spread σ of a distribution", "xLabel": "x", "yLabel": "density f(x)", "xRange": [-6, 8], "yRange": [0, 0.85], "controls": [{"name": "mu", "range": [-2, 4], "value": 1, "label": "mean μ"}, {"name": "sg", "range": [0.5, 3], "value": 1.5, "label": "std dev σ"}], "functions": [{"expr": "exp(-(x-mu)^2/(2*sg^2))/(sg*sqrt(2*pi))", "label": "f(x)", "color": "#2563eb"}], "points": [{"xExpr": "mu", "y": 0, "label": "μ = E[X]", "color": "#dc2626", "size": 7}, {"xExpr": "mu-sg", "y": 0, "label": "μ−σ", "color": "#16a34a", "size": 5}, {"xExpr": "mu+sg", "y": 0, "label": "μ+σ", "color": "#16a34a", "size": 5}]}
```

**Linearity** makes these easy to combine: $\mathbb{E}[aX+b]=a\mathbb{E}[X]+b$,
and for *independent* variables variances add. This is the backbone of error
propagation, risk and signal-to-noise ratios.

**Next:** the named distributions you'll keep meeting.
