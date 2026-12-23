# Interpolation & curve fitting

Given data points, we often need values *between* them.

- **Interpolation** passes a curve **through** the points (polynomial, or
  piecewise **splines**).
- **Fitting** (least squares) finds a simple curve **near** noisy points without
  hitting each one.

Tune a quadratic to sit among these points (the least-squares idea you met in the
Optimization course):

```plot
{"title": "Fit a curve to data (quadratic)", "xLabel": "x", "yLabel": "y", "xRange": [-0.5, 4.5], "yRange": [-1, 8], "controls": [{"name": "c0", "range": [-2, 3], "value": 1, "label": "c₀"}, {"name": "c1", "range": [-2, 3], "value": 0.5, "label": "c₁"}, {"name": "c2", "range": [-1, 2], "value": 0.3, "label": "c₂"}], "functions": [{"expr": "c0 + c1*x + c2*x^2", "label": "y = c₀ + c₁x + c₂x²", "color": "#dc2626"}], "series": [{"points": [[0, 1], [1, 1.8], [2, 3.3], [3, 5.1], [4, 7.2]], "label": "data", "color": "#2563eb"}], "points": [{"x": 0, "y": 1, "color": "#2563eb", "size": 6}, {"x": 1, "y": 1.8, "color": "#2563eb", "size": 6}, {"x": 2, "y": 3.3, "color": "#2563eb", "size": 6}, {"x": 3, "y": 5.1, "color": "#2563eb", "size": 6}, {"x": 4, "y": 7.2, "color": "#2563eb", "size": 6}]}
```

## The Runge trap

Fitting a **single high-degree polynomial** to many points backfires: it
oscillates wildly between them (the **Runge phenomenon**). Here is the classic
offender — a smooth bump that high-degree interpolation cannot tame:

```plot
{"title": "Runge phenomenon: high-degree fits oscillate", "xLabel": "x", "yLabel": "y", "xRange": [-1, 1], "yRange": [-0.5, 1.3], "functions": [{"expr": "1/(1 + 25*x^2)", "label": "f(x) = 1/(1+25x²)", "color": "#2563eb"}]}
```

The fix is **cubic splines**: low-degree polynomials stitched smoothly piece by
piece — the workhorse of graphics curves, animation, font outlines and sensor
calibration.

**Next:** integrating in time, and staying stable.
