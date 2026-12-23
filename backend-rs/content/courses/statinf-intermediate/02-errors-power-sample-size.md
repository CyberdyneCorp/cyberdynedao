# Errors, power & sample size

A test can be wrong two ways:

- **Type I error** (false positive, rate $\alpha$): reject $H_0$ when it's true.
- **Type II error** (false negative, rate $\beta$): fail to reject when $H_1$ is true.

**Power** $= 1-\beta$ is the chance of detecting a real effect. It grows with the
**effect size**, the **sample size**, and a larger $\alpha$. Below, the blue curve
is the world under $H_0$ and the red curve under a real effect of size $d$; the
green line is the decision cutoff. Slide the effect size and watch the curves
separate — the more they overlap, the more errors you make:

```plot
{"title": "H₀ vs a real effect of size d (overlap = errors)", "xLabel": "test statistic", "yLabel": "density", "xRange": [-4, 7], "yRange": [0, 0.45], "controls": [{"name": "d", "range": [0, 5], "value": 2.5, "label": "effect size d"}], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "H₀ (no effect)", "color": "#2563eb"}, {"expr": "exp(-(x-d)^2/2)/sqrt(2*pi)", "label": "H₁ (effect = d)", "color": "#dc2626"}], "points": [{"x": 1.96, "y": 0, "label": "decision cutoff", "color": "#16a34a", "size": 6}]}
```

This is why studies do a **power analysis** up front: to pick a sample size big
enough to catch an effect worth catching.

**Next:** the workhorse test for means — the t-test.
