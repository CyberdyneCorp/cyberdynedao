\
# Wiener filtering intro

The matched filter *detects* a known pulse; the **Wiener filter** *estimates* a
random signal $X(t)$ from a noisy observation $Y(t) = X(t) + N(t)$, minimising
the **mean-squared error** $E[(X - \hat X)^2]$.

For WSS signal and noise that are uncorrelated, the optimal (non-causal)
frequency response is a ratio of power spectral densities:

$$H(f) = \frac{S_X(f)}{S_X(f) + S_N(f)}.$$

Read it as a **frequency-by-frequency trust gauge**:
- Where the signal dominates ($S_X \gg S_N$), $H \approx 1$ — pass it through.
- Where noise dominates ($S_X \ll S_N$), $H \approx 0$ — suppress it.

It is the optimal smoother and the ancestor of the Kalman filter (its causal,
state-space recursive cousin). With a low-pass signal spectrum and white noise,
the Wiener filter naturally becomes a low-pass that follows the signal's
own band — vary the noise level and watch it tighten:

```plot
{"title": "Wiener filter gain H(f) = S_X / (S_X + S_N)", "xLabel": "frequency f", "yLabel": "|H(f)|", "xRange": [-4, 4], "yRange": [0, 1.1], "controls": [{"name": "sn", "range": [0.1, 2], "value": 0.3, "label": "noise PSD level S_N"}], "functions": [{"expr": "(1/(1+x^2))/((1/(1+x^2)) + sn)", "label": "|H(f)|", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "label": "passband: signal trusted", "color": "#16a34a", "size": 6}]}
```

**Next:** processes that grow and shrink — birth-death and queues.
