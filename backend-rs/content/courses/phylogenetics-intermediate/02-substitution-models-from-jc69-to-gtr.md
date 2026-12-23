
# Substitution models: from JC69 to GTR

Likelihood and Bayesian methods need a **probabilistic model** of how one
nucleotide changes into another. The standard framework is a **continuous-time
Markov chain** with an instantaneous **rate matrix** $Q$. The probability of
change over branch length $t$ is the matrix exponential $P(t) = e^{Qt}$.

Models form a nested hierarchy by relaxing assumptions:

- **JC69** — equal base frequencies, single rate.
- **K80 (K2P)** — distinct transition and transversion rates.
- **HKY85 / F81** — unequal base frequencies.
- **GTR** — the **general time-reversible** model: six exchangeability rates plus
  four base frequencies, the most general reversible nucleotide model.

```mermaid
flowchart LR
  JC["JC69"] --> K80["K80: ti/tv"]
  JC --> F81["F81: base freqs"]
  K80 --> HKY["HKY85"]
  F81 --> HKY
  HKY --> GTR["GTR (general time-reversible)"]
```

Under JC69, the probability that a site differs from its ancestor after time $t$
rises and **plateaus** at the equilibrium 3/4 — the source of saturation:
$$P_{\text{diff}}(t) = \frac{3}{4}\left(1 - e^{-\frac{4}{3}t}\right)$$

```plot
{"title": "JC69 probability of a difference vs branch length", "xLabel": "branch length (subst/site)", "yLabel": "P(site differs)", "xRange": [0, 6], "yRange": [0, 0.8], "grid": true, "functions": [{"expr": "0.75*(1-exp(-(4/3)*x))", "label": "P_diff(t)", "color": "#2563eb"}]}
```

**Next:** letting different sites evolve at different rates.
