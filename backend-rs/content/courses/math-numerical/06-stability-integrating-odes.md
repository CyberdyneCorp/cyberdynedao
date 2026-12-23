# Stability & integrating ODEs

To simulate $\dot y = f(t, y)$ we step forward. The simplest is **explicit
Euler**: $y_{n+1} = y_n + h\,f(t_n, y_n)$. Bigger steps are cheaper — but a step
that's *too* big doesn't just lose accuracy, it can **blow up**.

For decay $\dot y = -k y$, Euler multiplies by $(1 - kh)$ each step, so the error
grows unless

$$|1 - kh| < 1 \;\Leftrightarrow\; h < \frac{2}{k}.$$

Increase the rate $k$ and see the growth-per-step climb above 1 — past that, the
simulation oscillates and diverges:

```plot
{"title": "Euler stability: |1 − k·h| must stay below 1", "xLabel": "step size h", "yLabel": "growth factor per step", "xRange": [0, 1], "yRange": [0, 2.5], "controls": [{"name": "k", "range": [1, 8], "value": 4, "label": "decay rate k"}], "functions": [{"expr": "abs(1 - k*x)", "label": "|1 − k h|", "color": "#2563eb"}, {"expr": "1", "label": "stability limit", "color": "#dc2626"}]}
```

## Better steppers

- **Accuracy:** higher-order methods like **RK4** (Runge–Kutta) take cleverly
  weighted sub-steps for far less error at the same $h$.
- **Stiff systems** (very different time scales) force tiny explicit steps;
  **implicit** methods (backward Euler) stay stable at large $h$.

This is why physics engines, circuit simulators (SPICE) and weather models pick
their integrator and step size so carefully — the EOM lab in the Physics track
was a live example.

**Next:** code the solvers yourself.
