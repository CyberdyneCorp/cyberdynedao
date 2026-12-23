\
# Sensitivity & component selection

A design on paper assumes exact components; real resistors and capacitors carry
**tolerances** (±1%, ±5%, ±20%). **Sensitivity** measures how much a filter
parameter moves when a component does:

$$S_x^{y} = \frac{\partial y / y}{\partial x / x}
= \frac{x}{y}\,\frac{\partial y}{\partial x}.$$

A sensitivity of $1$ means a 1% part error gives a 1% shift in $\omega_0$ or $Q$.
High-Q stages are the troublemakers: **Q sensitivity grows roughly with Q**, so a
sharp filter built from loose parts drifts badly. The rough trend of Q error
against the design Q for a fixed component tolerance:

```plot
{"title": "Q error grows with the design Q (fixed part tolerance)", "xLabel": "design Q", "yLabel": "relative Q spread (a.u.)", "xRange": [0, 10], "yRange": [0, 3], "functions": [{"expr": "0.05*x + 0.03*x^2/10", "label": "≈ tolerance × sensitivity", "color": "#dc2626"}]}
```

Practical rules:

- Use **tighter-tolerance, low-temperature-coefficient** parts (C0G/NP0 caps,
  metal-film resistors) on the frequency-setting elements.
- Prefer topologies with **low sensitivity** (Sallen-Key at low Q; split a high-Q
  spec across more stages rather than one extreme stage).
- Pick **standard E-series** values and recompute the actual $\omega_0$, $Q$.

Good component selection is what separates a circuit that works on the bench from
one that works across temperature and across a production run.

**Next:** test what you have learned.
