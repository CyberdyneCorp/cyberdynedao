
# Discrete distributions: Binomial & Poisson

Counts of events follow a handful of canonical laws.

The **Binomial** $X\sim\text{Bin}(n,p)$ counts successes in $n$ independent trials
with success probability $p$:
$$P(X=k) = \binom{n}{k} p^k (1-p)^{n-k},\quad E[X]=np,\ \text{Var}=np(1-p).$$
Use it for "how many of 20 patients respond" when each responds independently with
probability $p$.

The **Poisson** $X\sim\text{Pois}(\lambda)$ counts rare events in a fixed
window — mutations per genome, colonies per plate, ER arrivals per hour:
$$P(X=k) = \frac{\lambda^k e^{-\lambda}}{k!},\quad E[X]=\text{Var}=\lambda.$$
It is the limit of the Binomial as $n\to\infty$, $p\to 0$ with $np=\lambda$ fixed.

The expected Poisson count grows linearly with the exposure window:

```plot
{"title": "Poisson mean λ vs exposure time", "xLabel": "exposure (hours)", "yLabel": "expected count", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "1*x", "label": "λ = rate × time", "color": "#16a34a"}]}
```

A telltale sign of Poisson data is mean ≈ variance; if variance is much larger
the data are **overdispersed** (often negative-binomial, common in RNA-seq).

**Next:** the Normal curve and the CLT.
