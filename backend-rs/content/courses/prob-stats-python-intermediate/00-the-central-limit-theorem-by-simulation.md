\
# The Central Limit Theorem by simulation

The **Central Limit Theorem (CLT)** is why the Normal distribution is
everywhere: the **mean of many independent samples** is approximately Normal,
*no matter the shape of the original distribution*. We can watch this happen.

Take a heavily skewed source — say an Exponential distribution — and repeatedly
average $n$ draws. As $n$ grows, the distribution of those sample means turns
into a bell curve, centred on the true mean, with standard error
$\sigma/\sqrt{n}$:

```python
import numpy as np

rng = np.random.default_rng(2024)

n = 30            # samples per mean
reps = 20_000     # how many means to simulate

# Source is Exponential(scale=2): mean = 2, std = 2 — strongly right-skewed.
draws = rng.exponential(scale=2.0, size=(reps, n))
sample_means = draws.mean(axis=1)        # one mean per row → 20,000 means

print(sample_means.mean())               # ≈ 2.0 (the true mean)
print(sample_means.std(ddof=1))          # ≈ 2 / sqrt(30) ≈ 0.365 (the SE)
```

The standard error shrinks only as $\sqrt{n}$: to halve the spread of the sample
mean you need **four times** the data. Increase $n$ and watch the sampling
distribution of $\bar x$ concentrate on the truth:

```plot
{"title": "CLT: sampling distribution of x̄ becomes Normal and tightens as n grows", "xLabel": "sample mean x̄", "yLabel": "density", "xRange": [0, 4], "yRange": [0, 3], "controls": [{"name": "n", "range": [1, 50], "value": 5, "step": 1, "label": "samples per mean n"}], "functions": [{"expr": "exp(-(x-2)^2/(2*4/n))/sqrt(2*pi*4/n)", "label": "distribution of x̄", "color": "#2563eb"}], "points": [{"x": 2, "y": 0, "label": "true mean μ = 2", "color": "#dc2626", "size": 7}]}
```

> **Why it matters.** The CLT justifies using Normal-based confidence intervals
> and t-tests even when the raw data is not Normal — as long as $n$ is large
> enough. It is the engine under the next several lessons.

The simulation recipe is short:

```mermaid
flowchart LR
    A[Pick any source distribution] --> B[Draw n values, take the mean]
    B --> C[Repeat many times]
    C --> D[Histogram of means is approximately Normal]
    D --> E[Centred on μ, std = σ/√n]
```

**Next:** turning the standard error into a confidence interval.
