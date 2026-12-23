\
# Correlation & covariance

**Covariance** measures whether two variables move together: positive when they
rise together, negative when one rises as the other falls. Its scale depends on
the units, so we usually standardise it into the **correlation coefficient**
$r \in [-1, 1]$:

$$r = \frac{\operatorname{cov}(x, y)}{s_x\, s_y}.$$

```python
import numpy as np

rng = np.random.default_rng(0)
x = rng.uniform(0, 10, 200)
y = 2 * x + rng.normal(0, 3, 200)        # strong positive linear relation

# Covariance matrix (diagonal = variances, off-diagonal = covariance)
cov = np.cov(x, y)                        # shape (2, 2)

# Pearson correlation matrix (diagonal = 1)
corr = np.corrcoef(x, y)
r = corr[0, 1]                            # the correlation between x and y
print(round(r, 3))                        # ≈ 0.9
```

**With pandas**, `.corr()` builds the whole correlation matrix across columns —
ideal for spotting related features in a table:

```python
import pandas as pd

df = pd.DataFrame({"x": x, "y": y, "noise": rng.normal(0, 1, 200)})
df.corr()                # 3×3 matrix; x–y ≈ 0.9, anything with noise ≈ 0
df["x"].corr(df["y"])    # single pairwise correlation
```

> **Correlation ≠ causation,** and $r$ only captures *linear* association. A
> perfect parabola can have $r \approx 0$. Always look at the scatter plot.

A strong positive correlation looks like points hugging a rising line:

```plot
{"title": "Strong positive correlation (r ≈ 0.9)", "xLabel": "x", "yLabel": "y", "xRange": [0, 10], "yRange": [0, 22], "functions": [{"expr": "2*x", "label": "trend y ≈ 2x", "color": "#94a3b8"}], "points": [{"x": 1, "y": 2.5, "color": "#2563eb", "size": 6}, {"x": 2.5, "y": 4.0, "color": "#2563eb", "size": 6}, {"x": 4, "y": 8.5, "color": "#2563eb", "size": 6}, {"x": 5.5, "y": 10.5, "color": "#2563eb", "size": 6}, {"x": 7, "y": 15.0, "color": "#2563eb", "size": 6}, {"x": 8.5, "y": 16.5, "color": "#2563eb", "size": 6}, {"x": 9.5, "y": 20.0, "label": "data", "color": "#dc2626", "size": 6}]}
```

The correlation strength scale:

```mermaid
flowchart LR
    N["r ≈ -1: strong negative"] --> Z["r ≈ 0: no linear relation"]
    Z --> P["r ≈ +1: strong positive"]
```

**Next:** turning correlation into a predictive line — regression.
