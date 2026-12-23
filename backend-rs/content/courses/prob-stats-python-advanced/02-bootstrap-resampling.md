\
# Bootstrap & resampling

When a closed-form standard error is hard (the median, a correlation, a ratio),
the **bootstrap** estimates uncertainty by **resampling the data itself**: draw
many samples *with replacement* from your sample, recompute the statistic each
time, and read the spread of those values.

```python
import numpy as np

rng = np.random.default_rng(2024)
data = np.array([4.1, 5.2, 3.8, 6.0, 4.7, 5.5, 4.9, 6.3, 5.1, 4.4])
n = data.size

B = 10_000
# Each row is one bootstrap resample (with replacement), shape (B, n).
idx = rng.integers(0, n, size=(B, n))
resamples = data[idx]

boot_means = resamples.mean(axis=1)     # the statistic on each resample
se = boot_means.std(ddof=1)             # bootstrap standard error
print(round(se, 4))
```

The **percentile confidence interval** is just the empirical quantiles of the
bootstrap distribution — and it works for *any* statistic, not only the mean:

```python
ci = np.percentile(boot_means, [2.5, 97.5])   # 95% bootstrap CI
print(ci)

# Same recipe for the median — no formula exists, but the bootstrap still works:
boot_medians = np.median(resamples, axis=1)
np.percentile(boot_medians, [2.5, 97.5])
```

The bootstrap distribution of the mean is approximately Normal, centred on the
sample mean, with spread equal to the standard error:

```plot
{"title": "Bootstrap distribution of the mean (≈ Normal, SE-wide)", "xLabel": "bootstrap mean", "yLabel": "density", "xRange": [4.2, 5.8], "yRange": [0, 3], "functions": [{"expr": "exp(-(x-5)^2/(2*0.04))/sqrt(2*pi*0.04)", "label": "bootstrap means", "color": "#2563eb"}], "points": [{"x": 5, "y": 0, "label": "sample mean", "color": "#dc2626", "size": 7}, {"x": 4.6, "y": 0, "color": "#16a34a", "size": 5}, {"x": 5.4, "y": 0, "label": "≈ 95% CI edges", "color": "#16a34a", "size": 5}]}
```

```mermaid
flowchart LR
    A[Original sample] --> B[Resample with replacement]
    B --> C[Recompute statistic]
    C --> D[Repeat B times]
    D --> E[Spread = SE; percentiles = CI]
```

> The bootstrap is astonishingly general: no distributional assumption, just
> resampling. Use it whenever the formula is missing or doubtful.

**Next:** estimating quantities by random simulation — Monte Carlo.
