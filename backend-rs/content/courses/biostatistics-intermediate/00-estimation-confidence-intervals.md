
# Estimation & confidence intervals

A **point estimate** is a single best guess (the sample mean $\bar x$ for $\mu$),
but it never lands exactly on the truth. A **confidence interval (CI)** reports a
plausible range plus its reliability.

For a mean with known-ish spread, the 95% CI is
$$\bar x \pm z_{0.975}\,\frac{s}{\sqrt n} = \bar x \pm 1.96\,\frac{s}{\sqrt n}.$$
With small $n$ and unknown $\sigma$ you swap $z$ for the **Student-t** critical
value $t_{n-1}$, which is slightly wider.

**Correct interpretation**: over many repeated samples, 95% of such intervals
contain $\mu$. It is *not* "95% probability $\mu$ is in this one interval". The
width shrinks only as $\sqrt n$ — quadrupling the sample halves the margin:

```plot
{"title": "Margin of error shrinks as 1/√n", "xLabel": "sample size n", "yLabel": "margin (× s)", "xRange": [1, 100], "yRange": [0, 2], "grid": true, "functions": [{"expr": "1.96/sqrt(x)", "label": "1.96 / √n", "color": "#2563eb"}]}
```

Reporting an estimate **with its CI** is far more informative than a bare number
or a lone p-value.

**Next:** the formal logic of hypothesis testing.
