\
# Poisson processes & shot noise

A **Poisson process** counts random arrivals (photons, electrons, packets) with
rate $\lambda$. The number $N(t)$ in an interval of length $t$ is Poisson:

$$P\{N(t) = k\} = \frac{(\lambda t)^k}{k!}\,e^{-\lambda t}, \qquad E[N(t)] = \operatorname{Var}[N(t)] = \lambda t.$$

Two defining features: **independent increments** (disjoint intervals are
independent) and **exponential inter-arrival times** with mean $1/\lambda$ —
memoryless waiting.

**Shot noise** is the current produced when discrete charges arrive as a Poisson
process: $i(t) = \sum_k q\, h(t - t_k)$. **Campbell's theorem** gives its mean and
variance, and the key engineering result is the **flat (white) low-frequency
PSD**:

$$S_i(f) = q\, I_{\text{dc}} \quad\text{(one-sided)}, \qquad \overline{i_n^2} = 2 q\, I_{\text{dc}}\, B,$$

where $I_{\text{dc}} = q\lambda$ is the average current and $B$ the bandwidth.
Shot noise scales with the DC current — fewer, larger charge packets are noisier
per amp.

The Poisson PMF for a few rates (drawn as a smooth envelope here):

```plot
{"title": "Poisson arrival statistics: spread grows with rate λt", "xLabel": "count k", "yLabel": "P(N=k) envelope", "xRange": [0, 16], "yRange": [0, 0.45], "controls": [{"name": "lt", "range": [1, 9], "value": 3, "label": "λt"}], "functions": [{"expr": "exp(-(x-lt)^2/(2*lt))/sqrt(2*pi*lt)", "label": "Poisson(λt) envelope", "color": "#2563eb"}], "points": [{"xExpr": "lt", "y": 0, "label": "mean = variance = λt", "color": "#dc2626", "size": 6}]}
```

**Next:** processes with memory of one step — Markov chains.
