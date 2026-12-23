
# The Normal distribution & the CLT

The **Normal** (Gaussian) distribution $N(\mu,\sigma^2)$ is the bell curve that
dominates statistics:
$$f(x) = \frac{1}{\sigma\sqrt{2\pi}}\,e^{-(x-\mu)^2/(2\sigma^2)}.$$
About **68%** of mass lies within $\mu\pm\sigma$, **95%** within $\mu\pm2\sigma$.
Standardising gives the **z-score** $z = \dfrac{x-\mu}{\sigma}$, putting any
Normal on the same $N(0,1)$ scale.

The **Central Limit Theorem (CLT)** explains its ubiquity: for almost any
population, the sample mean $\bar X$ of $n$ observations is approximately Normal,
centred at $\mu$ with **standard error** $\sigma/\sqrt n$ — regardless of the
population's shape, once $n$ is moderately large.

```plot
{"title": "Standard Normal density N(0,1)", "xLabel": "z", "yLabel": "density", "xRange": [-4, 4], "yRange": [0, 0.45], "grid": true, "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "φ(z)", "color": "#2563eb"}]}
```

The CLT is why means, proportions and regression coefficients get Normal-based
confidence intervals and z/t tests even when raw data are not Normal.

**Next:** test your foundations.
