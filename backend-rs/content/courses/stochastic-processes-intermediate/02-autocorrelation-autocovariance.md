\
# Autocorrelation & autocovariance

For a WSS process the **autocorrelation function** captures how a value relates
to itself $\tau$ seconds later:

$$R_X(\tau) = E\!\big[X(t)\,X(t+\tau)\big].$$

The **autocovariance** removes the mean:

$$C_X(\tau) = R_X(\tau) - \mu_X^2.$$

Essential properties:
- **Power at zero lag:** $R_X(0) = E[X^2(t)] \ge 0$ — the average power.
- **Even symmetry:** $R_X(-\tau) = R_X(\tau)$.
- **Maximum at the origin:** $|R_X(\tau)| \le R_X(0)$.
- It **decays** toward $\mu_X^2$ as $\tau \to \infty$ when distant samples
  decorrelate.

The *shape* tells you the bandwidth: a slowly decaying $R_X(\tau)$ means a
smooth, low-frequency (narrowband) process; a sharp spike means a fast,
broadband one. A classic example is $R_X(\tau) = e^{-|\tau|}$:

```plot
{"title": "Autocorrelation: slow vs fast decay", "xLabel": "lag τ", "yLabel": "R_X(τ)", "xRange": [-5, 5], "yRange": [0, 1.1], "functions": [{"expr": "exp(-abs(x))", "label": "slow decay (narrowband)", "color": "#2563eb"}, {"expr": "exp(-3*abs(x))", "label": "fast decay (broadband)", "color": "#dc2626"}], "points": [{"x": 0, "y": 1, "label": "R_X(0) = power", "color": "#16a34a", "size": 6}]}
```

This even, peaked-at-zero function is the bridge to the frequency domain — its
Fourier transform is the power spectral density.

**Next:** that transform, via the Wiener-Khinchin theorem.
