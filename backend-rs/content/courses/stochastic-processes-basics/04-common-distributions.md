\
# Common distributions

A handful of distributions cover most of engineering. Learn their PDF or PMF,
mean and variance.

**Gaussian (Normal)** $\mathcal{N}(\mu, \sigma^2)$ — the central-limit limit of
sums; mean $\mu$, variance $\sigma^2$:

$$f_X(x) = \frac{1}{\sigma\sqrt{2\pi}}\,e^{-(x-\mu)^2/(2\sigma^2)}.$$

**Uniform** $\mathcal{U}(a,b)$ — flat over $[a,b]$; mean $\tfrac{a+b}{2}$,
variance $\tfrac{(b-a)^2}{12}$.

**Exponential** (rate $\lambda$) — memoryless waiting time; mean $1/\lambda$,
variance $1/\lambda^2$:

$$f_X(x) = \lambda e^{-\lambda x}, \quad x \ge 0.$$

**Poisson** (rate $\lambda$) — counts of rare events; PMF
$P(X=k) = e^{-\lambda}\lambda^k/k!$, with **mean = variance = $\lambda$**.

Compare the two continuous shapes — symmetric Gaussian versus one-sided
exponential decay:

```plot
{"title": "Gaussian vs exponential PDFs", "xLabel": "x", "yLabel": "density", "xRange": [-3, 5], "yRange": [0, 1.1], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "Gaussian N(0,1)", "color": "#2563eb"}, {"expr": "exp(-x)", "label": "exponential (λ=1, x≥0)", "color": "#dc2626"}]}
```

The exponential and Poisson are two faces of the same coin: if events arrive as
a **Poisson** count, the **gaps between them are exponential** — the link we
exploit later for Poisson processes and shot noise.

**Next:** what happens when two random variables interact.
