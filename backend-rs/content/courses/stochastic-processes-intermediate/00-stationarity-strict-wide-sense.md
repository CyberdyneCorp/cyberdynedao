\
# Stationarity: strict & wide-sense

A process is easier to analyse when its statistics do not drift with time.

**Strict-sense stationary (SSS).** Every finite-dimensional distribution is
invariant under a time shift $\tau$: the joint statistics of
$\{X(t_1), \dots, X(t_n)\}$ equal those of $\{X(t_1+\tau), \dots, X(t_n+\tau)\}$
for all $\tau$. A strong, often unverifiable condition.

**Wide-sense stationary (WSS).** Only the first two moments must be
shift-invariant — the practical workhorse:

1. The mean is constant: $m_X(t) = E[X(t)] = \mu_X$ for all $t$.
2. The autocorrelation depends only on the **lag** $\tau = t_2 - t_1$:

$$R_X(t_1, t_2) = R_X(\tau) = E\!\big[X(t)\,X(t+\tau)\big].$$

SSS $\Rightarrow$ WSS; the converse holds for **Gaussian** processes, where the
two notions coincide. WSS is exactly the assumption that makes the power
spectral density well defined.

A constant mean line versus a drifting (non-stationary) mean:

```plot
{"title": "Constant mean (WSS) vs drifting mean (non-stationary)", "xLabel": "time t", "yLabel": "mean m_X(t)", "xRange": [0, 10], "yRange": [-1, 4], "functions": [{"expr": "1", "label": "WSS: m_X = const", "color": "#2563eb"}, {"expr": "0.3*x", "label": "non-stationary mean", "color": "#dc2626"}]}
```

**Next:** the autocorrelation function, the heart of second-order theory.
