\
# Expectation, variance & moments

The **expectation** (mean) is the probability-weighted average:

$$\mu = E[X] = \int_{-\infty}^{\infty} x\, f_X(x)\,dx \quad\text{(continuous)}, \qquad E[X] = \sum_k x_k\, p_k \quad\text{(discrete)}.$$

Expectation is **linear**: $E[aX + b] = a\,E[X] + b$, regardless of the
distribution. The **variance** measures spread about the mean:

$$\sigma^2 = \operatorname{Var}(X) = E\!\big[(X-\mu)^2\big] = E[X^2] - \mu^2.$$

The **standard deviation** is $\sigma = \sqrt{\operatorname{Var}(X)}$. More
generally the **$n$-th moment** is $E[X^n]$ and the **$n$-th central moment** is
$E[(X-\mu)^n]$: the 2nd central moment is the variance, the (normalised) 3rd is
**skewness**, and the 4th is **kurtosis**.

Variance grows with the square of a scale factor: $\operatorname{Var}(aX) = a^2
\operatorname{Var}(X)$. Increasing $\sigma$ lowers and widens the Gaussian PDF
while preserving unit area:

```plot
{"title": "Variance controls width: f(x) for changing σ", "xLabel": "x", "yLabel": "density", "xRange": [-8, 8], "yRange": [0, 0.85], "controls": [{"name": "sg", "range": [0.5, 3], "value": 1, "label": "std dev σ"}], "functions": [{"expr": "exp(-x^2/(2*sg^2))/(sg*sqrt(2*pi))", "label": "f(x)", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "label": "mean μ = 0", "color": "#dc2626", "size": 6}]}
```

These two numbers — mean and variance — are the bread and butter of the whole
course: every stationary process is described first by its mean and its
second-order structure.

**Next:** the named distributions you will meet again and again.
