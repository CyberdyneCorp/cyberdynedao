\
# Descriptive statistics with NumPy & pandas

Once data is in an array, **summarise** it. The centre (mean, median) and the
spread (variance, standard deviation, quantiles) are the first numbers you
report.

```python
import numpy as np

x = np.array([4.1, 5.2, 3.8, 6.0, 4.7, 5.5, 4.9, 6.3, 5.1, 4.4])

x.mean()                 # 5.0   — arithmetic mean
np.median(x)             # 5.0   — middle value (robust to outliers)
x.std(ddof=1)            # sample standard deviation (ddof=1 → divide by n-1)
x.var(ddof=1)            # sample variance
np.percentile(x, [25, 50, 75])   # quartiles Q1, median, Q3
x.min(), x.max(), x.ptp()        # min, max, peak-to-peak range
```

> **ddof matters.** `np.var`/`np.std` default to `ddof=0` (population, divide by
> $n$). For a *sample* estimate, use `ddof=1` to divide by $n-1$. The formula is
> $s^2 = \frac{1}{n-1}\sum_i (x_i - \bar x)^2$.

**pandas** gives you the same statistics on labelled `Series`/`DataFrame`, plus
the one-call summary `describe()`:

```python
import pandas as pd

s = pd.Series(x, name="response_ms")
s.mean(), s.median(), s.std()    # std() uses ddof=1 by default in pandas
s.quantile([0.25, 0.5, 0.75])

df = pd.DataFrame({"a": [1, 2, 3, 4], "b": [10, 20, 30, 40]})
df.describe()    # count, mean, std, min, 25%, 50%, 75%, max per column
```

For a Normal distribution the mean sits at the peak and about **68%** of the
data lies within one standard deviation, **95%** within two — drag the centre
$\mu$ and spread $\sigma$:

```plot
{"title": "Centre μ and spread σ summarised by a distribution", "xLabel": "x", "yLabel": "density", "xRange": [-6, 10], "yRange": [0, 0.85], "controls": [{"name": "mu", "range": [-2, 5], "value": 2, "label": "mean μ"}, {"name": "sg", "range": [0.5, 3], "value": 1.5, "label": "std dev σ"}], "functions": [{"expr": "exp(-(x-mu)^2/(2*sg^2))/(sg*sqrt(2*pi))", "label": "f(x)", "color": "#2563eb"}], "points": [{"xExpr": "mu", "y": 0, "label": "mean", "color": "#dc2626", "size": 7}, {"xExpr": "mu-sg", "y": 0, "color": "#16a34a", "size": 5}, {"xExpr": "mu+sg", "y": 0, "label": "±σ (68%)", "color": "#16a34a", "size": 5}]}
```

Mean vs median tells you about skew; the IQR ($Q_3 - Q_1$) and standard deviation
quantify spread. Always look at both centre and spread before going further.

**Next:** generating random data to experiment with.
