# Sampling & the Central Limit Theorem

We rarely measure a whole population — we take a **sample** and **estimate**.
Two results make that trustworthy.

- **Law of Large Numbers:** the sample mean converges to the true mean as $n$
  grows.
- **Central Limit Theorem (CLT):** for large $n$, the **sample mean** is
  approximately **Normal**, *whatever* the original distribution — with the same
  mean $\mu$ but a standard deviation of $\sigma/\sqrt{n}$.

That $\sqrt{n}$ is everything in statistics: to halve your error you need **four
times** the data. Increase the sample size $n$ and watch the distribution of the
sample mean tighten around the truth:

```plot
{"title": "CLT: the sample mean concentrates as n grows", "xLabel": "sample mean", "yLabel": "density", "xRange": [0, 6], "yRange": [0, 3], "controls": [{"name": "n", "range": [1, 50], "value": 1, "step": 1, "label": "sample size n"}], "functions": [{"expr": "exp(-(x-3)^2/(2/n))/sqrt(2*pi/n)", "label": "distribution of x̄", "color": "#2563eb"}], "points": [{"x": 3, "y": 0, "label": "true mean μ = 3", "color": "#dc2626", "size": 7}]}
```

## Confidence intervals

A 95% confidence interval is roughly $\bar x \pm 1.96\,\sigma/\sqrt{n}$ — the
margin of error in every poll. Narrower bars need more samples, by that same
$\sqrt{n}$ law.

Real uses: **A/B testing**, polling, quality control, Monte-Carlo error bars, and
estimating model accuracy from a test set.

**Next:** simulate it all in code.
