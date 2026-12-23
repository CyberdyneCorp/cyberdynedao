# Sampling distributions & standard error

Take many samples of size $n$ and compute $\bar x$ each time — those means have
their own distribution, the **sampling distribution**. Two facts (from the CLT)
make inference possible:

- It is centred on the true mean $\mu$ (the estimate is **unbiased**).
- Its spread — the **standard error** — is $\mathrm{SE} = \dfrac{\sigma}{\sqrt n}$.

So bigger samples give a *tighter* estimate, but only as $\sqrt n$: to halve the
error you need **four times** the data. Increase $n$ and watch the sampling
distribution of $\bar x$ concentrate on the truth:

```plot
{"title": "Sampling distribution of x̄ tightens as n grows", "xLabel": "sample mean x̄", "yLabel": "density", "xRange": [0, 6], "yRange": [0, 3], "controls": [{"name": "n", "range": [1, 50], "value": 1, "step": 1, "label": "sample size n"}], "functions": [{"expr": "exp(-(x-3)^2/(2/n))/sqrt(2*pi/n)", "label": "distribution of x̄", "color": "#2563eb"}], "points": [{"x": 3, "y": 0, "label": "true mean μ = 3", "color": "#dc2626", "size": 7}]}
```

The standard error is the single most important quantity in applied statistics —
it's the ± on every estimate.

**Next:** turning the standard error into a confidence interval.
