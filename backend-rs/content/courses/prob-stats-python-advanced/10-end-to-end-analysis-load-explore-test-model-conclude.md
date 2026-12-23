\
# End-to-end analysis: load, explore, test, model, conclude

A real analysis chains everything you have learned. Here we compare two store
layouts (A vs B) on daily sales, then model the trend over time.

**1 — Load & inspect (pandas):**

```python
import numpy as np
import pandas as pd
from scipy import stats

rng = np.random.default_rng(7)
days = np.arange(60)
sales_a = 100 + 0.5 * days + rng.normal(0, 10, 60)
sales_b = 110 + 0.5 * days + rng.normal(0, 10, 60)

df = pd.DataFrame({
    "day": np.r_[days, days],
    "layout": ["A"] * 60 + ["B"] * 60,
    "sales": np.r_[sales_a, sales_b],
})
df.head()
df.groupby("layout")["sales"].describe()   # explore each group
```

**2 — Explore (descriptive + correlation):**

```python
df.groupby("layout")["sales"].agg(["mean", "std", "count"])
df[df.layout == "B"][["day", "sales"]].corr()   # does sales trend with day?
```

**3 — Test (scipy.stats): is B really better than A?**

```python
a = df.loc[df.layout == "A", "sales"]
b = df.loc[df.layout == "B", "sales"]
t_stat, p = stats.ttest_ind(b, a, equal_var=False)
print(round(t_stat, 2), round(p, 4))     # p < 0.05 → B's mean is higher
```

**4 — Model (linear regression on the trend):**

```python
reg = stats.linregress(df.loc[df.layout == "B", "day"],
                       df.loc[df.layout == "B", "sales"])
print(round(reg.slope, 3), round(reg.rvalue**2, 3))   # daily growth and R²
```

**5 — Conclude.** Report the effect size, its confidence interval, and the
p-value together — never a bare "significant":

```python
diff = b.mean() - a.mean()
se = np.sqrt(b.var(ddof=1) / b.size + a.var(ddof=1) / a.size)
ci = (diff - 1.96 * se, diff + 1.96 * se)
print(f"B beats A by {diff:.1f} units, 95% CI {ci[0]:.1f}..{ci[1]:.1f}, p={p:.4f}")
```

The two groups separate, and each rises along its regression line — the picture
that backs the conclusion:

```plot
{"title": "Layout B (red) sits above A (blue), both trending up with day", "xLabel": "day", "yLabel": "sales", "xRange": [0, 60], "yRange": [90, 150], "functions": [{"expr": "100 + 0.5*x", "label": "A trend", "color": "#2563eb"}, {"expr": "110 + 0.5*x", "label": "B trend", "color": "#dc2626"}], "points": [{"x": 0, "y": 100, "label": "A start", "color": "#2563eb", "size": 6}, {"x": 60, "y": 130, "color": "#2563eb", "size": 6}, {"x": 0, "y": 110, "label": "B start", "color": "#dc2626", "size": 6}, {"x": 60, "y": 140, "label": "B end", "color": "#dc2626", "size": 6}]}
```

The complete pipeline, start to finish:

```mermaid
flowchart LR
    A[Load with pandas] --> B[Explore: describe, corr]
    B --> C[Test: scipy.stats]
    C --> D[Model: linregress]
    D --> E[Conclude: effect + CI + p]
```

**Next:** test what you've learned.
