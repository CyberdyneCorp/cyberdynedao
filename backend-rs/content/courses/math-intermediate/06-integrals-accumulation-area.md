# Integrals: accumulation & area

If the derivative is a *rate*, the **integral** is the *total accumulated*. It is
the area under a curve:

$$\int_a^b f(x)\,dx = \text{(area between } f \text{ and the axis)}.$$

The **Fundamental Theorem of Calculus** ties them together: integrating a rate
recovers the quantity. Distance is the integral of speed; energy is the integral
of power; charge is the integral of current; probability is the area under a
density.

Press **Play** to sweep the upper limit $b$: the moving dot is the **running
area** under $\sin x$, which traces out its integral $1 - \cos x$:

```plot
{"title": "Integral = accumulated area", "xLabel": "x", "yLabel": "y", "xRange": [0, 6.283], "yRange": [-1.3, 2.3], "animate": {"param": "b", "range": [0, 6.283], "label": "upper limit b"}, "functions": [{"expr": "sin(x)", "label": "rate f(x) = sin x", "color": "#2563eb"}, {"expr": "1 - cos(x)", "label": "total ∫₀ˣ f = 1 − cos x", "color": "#16a34a"}], "points": [{"xExpr": "b", "yExpr": "1 - cos(b)", "label": "area so far", "color": "#dc2626", "size": 7, "trail": true}]}
```

When $\sin x$ is positive the area grows; once it goes negative (after $\pi$) the
running total falls again — area below the axis counts as negative.

In code you rarely integrate by hand: you sum many thin slices (a **Riemann
sum**), which is exactly what `numpy.trapz` or an ODE solver does numerically —
the topic of the Advanced course.

**Next:** test what you've learned.
