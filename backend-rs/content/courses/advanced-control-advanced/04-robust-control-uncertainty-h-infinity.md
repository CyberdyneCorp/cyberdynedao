# Robust control & uncertainty (H-infinity)

Every model is wrong: parameters drift, dynamics go unmodelled, sensors are
noisy. **Robust control** designs a *single fixed* controller that is guaranteed
to remain **stable and performant** across a whole set of plausible plants, not
just the nominal one.

We model uncertainty explicitly — e.g. a multiplicative perturbation
$G(s) = G_0(s)\,(1 + \Delta(s))$ with $\|\Delta\|_\infty \le 1$ — and ask the
controller to tolerate **any** such $\Delta$.

## The H-infinity idea

The **$\mathcal{H}_\infty$ norm** of a transfer function is its largest gain over
all frequencies — the worst case:

$$\|T\|_\infty = \sup_{\omega} |T(j\omega)|.$$

$\mathcal{H}_\infty$ design **minimises this worst-case gain** from disturbances
to errors, so it optimises for the nastiest input the system could see (unlike
LQR/$\mathcal{H}_2$, which optimises an *average*). The famous **small-gain
theorem** then certifies stability: a feedback loop of stable blocks stays stable
if the loop gain stays below 1 at every frequency. Below, a sensitivity-style
worst-case gain curve kept under a robustness bound across the band:

```plot
{"title": "H-infinity: keep the worst-case gain under a bound at all ω", "xLabel": "frequency ω", "yLabel": "closed-loop gain |T(jω)|", "xRange": [0, 10], "yRange": [0, 2.2], "functions": [{"expr": "1.6*x/sqrt(x^2 + 4)", "label": "achieved gain |T(jω)|", "color": "#2563eb"}, {"expr": "1.8 + 0*x", "label": "robustness bound (γ)", "color": "#dc2626"}]}
```

The trade-off is the **robustness–performance** tension: a controller hardened
against the worst case is necessarily more conservative (slower, lower bandwidth)
than one tuned for the nominal plant. $\mu$-synthesis extends this to structured
uncertainty.

**Next:** what if the plant changes while we run? Adaptive control.
