# Floating point, error & conditioning

Computers store reals in finite precision (**floating point**), so almost every
number is slightly rounded. Famously `0.1 + 0.2 != 0.3`. Two error sources fight
each other:

- **Round-off** — accumulated tiny representation errors (worse with *more*
  operations / *smaller* steps).
- **Truncation** — error from approximating a limit with a finite step
  (smaller with *smaller* steps).

For a finite-difference derivative the **total error** is U-shaped: shrink the
step $h$ and truncation falls but round-off rises. There's a sweet spot —
smaller is *not* always better:

```plot
{"title": "Step size: truncation vs round-off (total error)", "xLabel": "step size h", "yLabel": "error", "xRange": [0.002, 0.1], "yRange": [0, 0.12], "controls": [{"name": "eps", "range": [0.00002, 0.001], "value": 0.0001, "label": "round-off level"}], "functions": [{"expr": "x", "label": "truncation ∝ h", "color": "#94a3b8"}, {"expr": "eps/x", "label": "round-off ∝ 1/h", "color": "#cbd5e1"}, {"expr": "x + eps/x", "label": "total error", "color": "#2563eb"}]}
```

## Conditioning & cancellation

A problem is **ill-conditioned** if tiny input changes cause big output changes
(e.g. solving a near-singular linear system). **Catastrophic cancellation** —
subtracting two nearly-equal numbers — destroys significant digits; the fix is
usually a rearranged, *stable* formula (like the alternate quadratic-root form).
Tracking **absolute vs relative error** keeps these honest.

**Next:** solving equations numerically.
