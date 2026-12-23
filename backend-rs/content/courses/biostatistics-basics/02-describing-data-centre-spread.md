
# Describing data: centre & spread

Before any inference, summarise the sample.

**Centre**
- **Mean** $\bar x = \frac1n\sum x_i$ — the balance point, sensitive to outliers.
- **Median** — the middle value, robust to outliers and skew.
- **Mode** — the most frequent value.

**Spread**
- **Variance** $s^2 = \frac1{n-1}\sum (x_i-\bar x)^2$ and **standard deviation** $s$.
- **IQR** = $Q_3 - Q_1$, the middle-50% range, paired with the median.

Skewed biological data (incubation times, viral loads) pull the mean away from
the median, so report the median + IQR there. For a roughly Normal variable the
mean sits at the peak; drag $\sigma$ to see the spread widen:

```plot
{"title": "Centre and spread of a distribution", "xLabel": "value", "yLabel": "density", "xRange": [-6, 12], "yRange": [0, 0.85], "grid": true, "functions": [{"expr": "exp(-(x-3)^2/(2*1.5^2))/(1.5*sqrt(2*pi))", "label": "density", "color": "#2563eb"}]}
```

Always look at the data first: a histogram or boxplot reveals skew, outliers and
multiple peaks that a single number hides.

**Next:** the language of probability.
