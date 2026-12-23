\
# Probability foundations & random sampling

A **probability** is a number in $[0, 1]$ describing how likely an event is.
Over many independent trials, the observed frequency of an event converges to
its probability — the **law of large numbers**. We simulate this in Python with
**`numpy.random`**.

Modern NumPy uses an explicit **`Generator`** seeded for reproducibility — prefer
it over the legacy `np.random.seed` / `np.random.rand` functions:

```python
import numpy as np

rng = np.random.default_rng(seed=2024)   # reproducible Generator

rng.random(3)                # 3 floats uniform in [0, 1)
rng.integers(1, 7, size=10)  # 10 dice rolls in 1..6
rng.normal(loc=0, scale=1, size=5)       # 5 standard-Normal draws
rng.choice(["A", "B", "C"], size=4)      # sample categories (with replacement)
rng.choice(20, size=5, replace=False)    # sample 5 distinct positions
```

**Law of large numbers in code** — a fair coin's running proportion of heads
settles toward 0.5 as we flip more:

```python
rng = np.random.default_rng(0)
flips = rng.integers(0, 2, size=10_000)      # 0 = tails, 1 = heads
running_mean = np.cumsum(flips) / np.arange(1, flips.size + 1)
running_mean[-1]    # ≈ 0.5 once n is large
```

The running proportion wobbles a lot early on, then converges to the true
probability $p = 0.5$:

```plot
{"title": "Law of large numbers: 1/sqrt(n) envelope shrinks toward p = 0.5", "xLabel": "number of flips n", "yLabel": "proportion of heads", "xRange": [1, 200], "yRange": [0, 1], "functions": [{"expr": "0.5", "label": "true p = 0.5", "color": "#dc2626"}, {"expr": "0.5 + 1/sqrt(x)", "label": "0.5 + 1/sqrt(n)", "color": "#94a3b8"}, {"expr": "0.5 - 1/sqrt(x)", "label": "0.5 - 1/sqrt(n)", "color": "#94a3b8"}]}
```

> **Reproducibility rule.** Seed once per experiment with
> `np.random.default_rng(seed)` and reuse that `rng`. Same seed → same numbers,
> which is essential for debuggable, shareable analysis.

**Next:** the named distributions those samples come from.
