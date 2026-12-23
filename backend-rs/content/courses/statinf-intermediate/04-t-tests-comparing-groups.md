# t-tests: comparing groups

To compare a mean against a value, or two group means against each other, we use
a **t-test**. The **t-statistic** is the difference measured in standard errors:

$$t = \frac{\bar x_A - \bar x_B}{\mathrm{SE}_{\text{diff}}}.$$

When the sample is small and $\sigma$ is estimated from the data, the right
reference is the **Student's t-distribution** (heavier tails than the Normal),
converging to the Normal as $n$ grows. Two groups are "significantly different"
when their distributions separate relative to their spread — slide the gap:

```plot
{"title": "Two groups: significant when they separate vs their spread", "xLabel": "measurement", "yLabel": "density", "xRange": [-4, 8], "yRange": [0, 0.45], "controls": [{"name": "sep", "range": [0, 5], "value": 2, "label": "difference in means"}], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "group A", "color": "#2563eb"}, {"expr": "exp(-(x-sep)^2/2)/sqrt(2*pi)", "label": "group B", "color": "#dc2626"}]}
```

Paired vs unpaired, equal vs unequal variances pick the exact variant — but the
idea is always *signal (difference) over noise (standard error)*.

**Next:** the most common real test — A/B testing.
