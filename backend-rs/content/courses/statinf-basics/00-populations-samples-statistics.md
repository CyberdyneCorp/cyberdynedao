# Populations, samples & statistics

Statistics is the science of drawing conclusions about a **population** (everyone
/ everything we care about) from a **sample** (the few we actually measure).

- A **parameter** describes the population — the true mean $\mu$, true proportion
  $p$. Usually unknown.
- A **statistic** is computed from the sample — the sample mean $\bar x$, sample
  proportion $\hat p$. We use it to **estimate** the parameter.

The catch: a sample is random, so a statistic is random too. Below is a
population (a Normal with mean $\mu = 3$); any one sample's mean lands *near* 3
but rarely exactly on it — quantifying that wobble is the whole game:

```plot
{"title": "Population distribution (true mean μ = 3)", "xLabel": "value", "yLabel": "density", "xRange": [-2, 8], "yRange": [0, 0.45], "functions": [{"expr": "exp(-(x-3)^2/2)/sqrt(2*pi)", "label": "population", "color": "#2563eb"}], "points": [{"x": 3, "y": 0, "label": "μ = 3 (unknown in practice)", "color": "#dc2626", "size": 7}]}
```

Good sampling must be **representative** (ideally random) — biased samples break
everything downstream, no matter how much data you collect.

**Next:** summarising a sample.
