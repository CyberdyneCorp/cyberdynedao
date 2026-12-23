# Confidence intervals

A point estimate ($\bar x = 3.2$) is never the whole story — we report a range
that plausibly contains the true value. A **95% confidence interval** is

$$\bar x \;\pm\; 1.96\,\frac{\sigma}{\sqrt n}.$$

(The $1.96$ is the Normal's 95% cutoff; other confidence levels change it.) Its
**meaning**: if you repeated the whole experiment many times, about 95% of the
intervals you build would cover the true $\mu$. The red markers are the interval
edges — increase $n$ and watch the interval **shrink** around the mean:

```plot
{"title": "95% confidence interval narrows with sample size", "xLabel": "x̄", "yLabel": "density", "xRange": [0, 6], "yRange": [0, 3], "controls": [{"name": "n", "range": [1, 50], "value": 4, "step": 1, "label": "sample size n"}], "functions": [{"expr": "exp(-(x-3)^2/(2/n))/sqrt(2*pi/n)", "label": "sampling distribution", "color": "#2563eb"}], "points": [{"xExpr": "3 - 1.96/sqrt(n)", "y": 0, "label": "lower 95%", "color": "#dc2626", "size": 7}, {"xExpr": "3 + 1.96/sqrt(n)", "y": 0, "label": "upper 95%", "color": "#dc2626", "size": 7}]}
```

A wider interval = more confidence but less precision; tightening it (more data)
is exactly the margin-of-error reported in every poll.

**Next:** test what you've learned.
