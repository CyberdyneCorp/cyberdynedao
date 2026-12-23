# Distributions you'll actually use

A handful of distributions model most real situations.

- **Bernoulli / Binomial** — yes/no trials. Number of successes in $n$ tries
  (coin flips, click-through, defective parts).
- **Poisson** — counts of rare events in an interval (arrivals per minute, server
  requests, typos per page). One parameter, the rate $\lambda$.
- **Uniform** — every value equally likely (an ideal random generator).
- **Exponential** — waiting time *until* the next event (time between arrivals,
  component lifetime). Memoryless.
- **Normal (Gaussian)** — the bell curve; sums of many small effects (measurement
  noise, heights), and the limit in the CLT lesson.

## The Gaussian

$$f(x) = \frac{1}{\sigma\sqrt{2\pi}}\,e^{-(x-\mu)^2/(2\sigma^2)}.$$

It's everywhere because of the Central Limit Theorem. Reshape it:

```plot
{"title": "The Normal (Gaussian) distribution", "xLabel": "x", "yLabel": "density", "xRange": [-8, 8], "yRange": [0, 0.85], "controls": [{"name": "mu", "range": [-3, 3], "value": 0, "label": "mean μ"}, {"name": "sg", "range": [0.5, 3], "value": 1, "label": "std dev σ"}], "functions": [{"expr": "exp(-(x-mu)^2/(2*sg^2))/(sg*sqrt(2*pi))", "label": "Normal(μ, σ)", "color": "#2563eb"}]}
```

## The Exponential (waiting times)

$$f(x) = \lambda e^{-\lambda x}, \quad x \ge 0, \qquad \mathbb{E}[X] = 1/\lambda.$$

Higher rate $\lambda$ → shorter waits. This models queue inter-arrival times and
time-to-failure in reliability engineering:

```plot
{"title": "Exponential: time until the next event", "xLabel": "wait time", "yLabel": "density", "xRange": [0, 6], "yRange": [0, 3], "controls": [{"name": "lam", "range": [0.3, 3], "value": 1, "label": "rate λ"}], "functions": [{"expr": "lam*exp(-lam*x)", "label": "λ e^(−λx)", "color": "#dc2626"}]}
```

## A discrete one: Poisson(λ = 3)

Counts come in spikes (a **PMF**), here the probability of seeing $k$ events when
the average is 3:

```plot
{"title": "Poisson(λ = 3) PMF", "xLabel": "count k", "yLabel": "P(k)", "xRange": [0, 11], "yRange": [0, 0.27], "grid": true, "series": [{"points": [[0, 0.0498], [1, 0.1494], [2, 0.224], [3, 0.224], [4, 0.168], [5, 0.1008], [6, 0.0504], [7, 0.0216], [8, 0.0081], [9, 0.0027], [10, 0.0008]], "label": "P(k)", "color": "#16a34a"}], "points": [{"x": 3, "y": 0.224, "label": "mode ≈ λ", "color": "#dc2626", "size": 6}]}
```

**Next:** updating beliefs with evidence — Bayes.
