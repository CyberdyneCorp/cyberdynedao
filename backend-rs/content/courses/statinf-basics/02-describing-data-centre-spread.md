# Describing data: centre & spread

Before inferring anything, summarise the data.

**Centre**
- **Mean** $\bar x = \frac1n\sum x_i$ — the balance point (sensitive to outliers).
- **Median** — the middle value (robust to outliers).
- **Mode** — the most common value.

**Spread**
- **Variance** $s^2 = \frac1{n-1}\sum (x_i-\bar x)^2$ and **standard deviation** $s$.
- **Quantiles / IQR** — percentiles and the middle-50% range.

For a Normal, the mean sits at the peak and about **68%** of the data lies within
one standard deviation, **95%** within two. Drag $\mu$ (centre) and $\sigma$
(spread):

```plot
{"title": "Centre μ and spread σ of a distribution", "xLabel": "x", "yLabel": "density", "xRange": [-6, 10], "yRange": [0, 0.85], "controls": [{"name": "mu", "range": [-2, 5], "value": 2, "label": "mean μ"}, {"name": "sg", "range": [0.5, 3], "value": 1.5, "label": "std dev σ"}], "functions": [{"expr": "exp(-(x-mu)^2/(2*sg^2))/(sg*sqrt(2*pi))", "label": "f(x)", "color": "#2563eb"}], "points": [{"xExpr": "mu", "y": 0, "label": "mean", "color": "#dc2626", "size": 7}, {"xExpr": "mu-sg", "y": 0, "color": "#16a34a", "size": 5}, {"xExpr": "mu+sg", "y": 0, "label": "±σ (68%)", "color": "#16a34a", "size": 5}]}
```

Skew, outliers and the mean-vs-median gap are the first things to check in any
dataset.

**Next:** how the sample mean itself is distributed.
