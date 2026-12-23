\
# Common distributions with scipy.stats

Most data is modelled with a handful of named **distributions**. `scipy.stats`
gives each one the same interface: `pmf`/`pdf` (probability), `cdf` (cumulative),
`ppf` (quantile/inverse-cdf), `rvs` (random draws), plus `mean`, `var`.

**Discrete** distributions use `pmf` (probability *mass*):

```python
from scipy import stats

# Binomial: number of successes in n=10 trials, success prob p=0.3
binom = stats.binom(n=10, p=0.3)
binom.pmf(3)        # P(exactly 3 successes)
binom.cdf(3)        # P(at most 3 successes)
binom.mean()        # n*p = 3.0
binom.rvs(size=5, random_state=0)   # 5 random counts

# Poisson: count of events with average rate lam=4
pois = stats.poisson(mu=4)
pois.pmf(2)         # P(exactly 2 events)
```

**Continuous** distributions use `pdf` (probability *density*):

```python
from scipy import stats

# Uniform on [0, 1] (loc=0, scale=1)
unif = stats.uniform(loc=0, scale=1)
unif.pdf(0.5)       # 1.0 — flat density

# Normal with mean 3, std 1
norm = stats.norm(loc=3, scale=1)
norm.pdf(3)         # density at the peak ≈ 0.399
norm.cdf(3)         # 0.5 — half the mass below the mean
norm.ppf(0.975)     # ≈ 1.96*scale + loc — the 97.5% quantile
norm.rvs(size=4, random_state=1)
```

Here is that Normal PDF, $f(x) = \frac{1}{\sigma\sqrt{2\pi}} e^{-(x-\mu)^2/2\sigma^2}$,
with $\mu = 3,\ \sigma = 1$:

```plot
{"title": "Normal PDF from scipy.stats.norm(loc=3, scale=1)", "xLabel": "value", "yLabel": "density", "xRange": [-2, 8], "yRange": [0, 0.45], "functions": [{"expr": "exp(-(x-3)^2/2)/sqrt(2*pi)", "label": "Normal(3, 1)", "color": "#2563eb"}], "points": [{"x": 3, "y": 0, "label": "mean μ = 3", "color": "#dc2626", "size": 7}]}
```

The distribution families fall into a small map you will reuse constantly:

```mermaid
flowchart TD
    R[Random quantity] --> D{Discrete or continuous?}
    D -->|Discrete| DC{What kind?}
    DC -->|Yes/no count in n trials| BIN[Binomial]
    DC -->|Count of rare events| POIS[Poisson]
    D -->|Continuous| CC{Shape?}
    CC -->|Flat on an interval| UNI[Uniform]
    CC -->|Bell-shaped| NORM[Normal]
    CC -->|Time between events| EXP[Exponential]
```

**Next:** turning data into pictures.
