\
# Approximation theory: Butterworth, Chebyshev, elliptic, Bessel

An ideal "brick-wall" filter is unrealisable, so we **approximate** it. Each
classical family optimises something different:

- **Butterworth** — maximally **flat** passband, monotonic, gentle knee.
  $|H|^2 = 1/(1+(\omega/\omega_c)^{2n})$.
- **Chebyshev I** — allows equal **ripple in the passband** to buy a much steeper
  transition for the same order.
- **Chebyshev II (inverse)** — flat passband, equal ripple in the **stopband**.
- **Elliptic (Cauer)** — ripple in **both** bands; the **steepest** transition for
  a given order, at the cost of worse phase.
- **Bessel** — sacrifices steepness for **maximally flat group delay** (linear
  phase), so pulse shapes pass through undistorted.

Butterworth magnitude sharpens as the order $n$ rises but stays flat in the
passband:

```plot
{"title": "Butterworth magnitude: flatter & steeper as order n grows", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 3], "yRange": [0, 1.1], "controls": [{"name": "n", "range": [1, 8], "value": 4, "step": 1, "label": "order n"}], "functions": [{"expr": "1/sqrt(1+x^(2*n))", "label": "1/√(1+(ω/ωc)^2n)", "color": "#2563eb"}], "points": [{"x": 1, "y": 0.707, "label": "−3 dB", "color": "#dc2626", "size": 6}]}
```

Butterworth vs a 4th-order Chebyshev with passband ripple — the rippled curve
falls faster past the edge:

```plot
{"title": "Butterworth vs Chebyshev I (same order): ripple buys steepness", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 3], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^8)", "label": "Butterworth n=4", "color": "#2563eb"}, {"expr": "1/sqrt(1+0.5*(8*x^4-8*x^2+1)^2)", "label": "Chebyshev I n=4 (ripple)", "color": "#dc2626"}]}
```

The choice is a **trade-off triangle**: flatness, steepness and phase/transient
behaviour — you cannot have all three.

**Next:** where these come from — the pole-zero pattern.
