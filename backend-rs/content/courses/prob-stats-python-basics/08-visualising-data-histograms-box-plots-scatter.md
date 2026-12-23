\
# Visualising data: histograms, box plots & scatter

Numbers summarise; **pictures reveal**. Three plots cover most exploratory needs.

**Histogram** — the shape of one variable's distribution. `np.histogram` gives
you the raw counts; `matplotlib` draws them:

```python
import numpy as np
import matplotlib.pyplot as plt

rng = np.random.default_rng(0)
data = rng.normal(loc=50, scale=8, size=1000)

counts, edges = np.histogram(data, bins=20)   # counts per bin, bin edges
plt.hist(data, bins=20, density=True)         # density=True → area sums to 1
plt.xlabel("value"); plt.ylabel("density")
```

**Box plot** — centre, spread and outliers at a glance (median line, the IQR
box from $Q_1$ to $Q_3$, whiskers, and outlier points):

```python
groups = [rng.normal(50, 8, 200), rng.normal(55, 12, 200)]
plt.boxplot(groups, labels=["A", "B"])
```

**Scatter** — the relationship between two variables:

```python
x = rng.uniform(0, 10, 100)
y = 2 * x + rng.normal(0, 2, 100)     # linear trend plus noise
plt.scatter(x, y, alpha=0.6)
plt.xlabel("x"); plt.ylabel("y")
```

A histogram of Normal data traces out the bell curve as the sample grows large —
the smooth density it approximates:

```plot
{"title": "Histogram of Normal data approaches its density", "xLabel": "value", "yLabel": "density", "xRange": [26, 74], "yRange": [0, 0.055], "functions": [{"expr": "exp(-(x-50)^2/(2*64))/(8*sqrt(2*pi))", "label": "Normal(50, 8) density", "color": "#2563eb"}], "points": [{"x": 50, "y": 0, "label": "mean = 50", "color": "#dc2626", "size": 7}, {"x": 42, "y": 0, "color": "#16a34a", "size": 5}, {"x": 58, "y": 0, "label": "±σ", "color": "#16a34a", "size": 5}]}
```

Choosing the right chart is a quick decision:

```mermaid
flowchart TD
    Q{What do you want to see?} -->|Distribution of one variable| H[Histogram]
    Q -->|Compare groups / spot outliers| B[Box plot]
    Q -->|Relationship between two variables| S[Scatter plot]
    Q -->|Trend over an ordered axis| L[Line plot]
```

**Next:** organising data into tables with pandas.
