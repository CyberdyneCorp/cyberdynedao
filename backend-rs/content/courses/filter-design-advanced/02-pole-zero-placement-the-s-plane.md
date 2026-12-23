\
# Pole-zero placement & the s-plane

Every approximation is really a **pattern of poles and zeros** in the complex
$s$-plane.

- **Poles** must lie in the **left half-plane** ($\sigma < 0$) for stability; their
  distance from the $j\omega$ axis sets damping (and Q), their height sets the
  resonant frequency.
- **Butterworth poles** sit on a **circle** of radius $\omega_c$, equally spaced —
  that even spacing is exactly what makes the passband maximally flat.
- **Chebyshev poles** lie on an **ellipse** (closer to the axis → higher Q →
  steeper but peakier).
- **Zeros** on the $j\omega$ axis create transmission **nulls** (notches);
  elliptic filters place finite zeros just past the band edge to crush the
  stopband.

The pole angles for an order-4 Butterworth, distributed around the unit circle:

```plot
{"title": "Butterworth poles lie on a circle (order 4 shown by angle)", "xLabel": "σ (real)", "yLabel": "jω (imag)", "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "functions": [{"expr": "sqrt(1-x^2)", "label": "unit circle (upper)", "color": "#cbd5e1"}], "points": [{"x": -0.383, "y": 0.924, "label": "pole", "color": "#dc2626", "size": 6}, {"x": -0.924, "y": 0.383, "label": "pole", "color": "#dc2626", "size": 6}, {"x": -0.383, "y": -0.924, "color": "#dc2626", "size": 6}, {"x": -0.924, "y": -0.383, "color": "#dc2626", "size": 6}]}
```

Mapping each conjugate pole pair to a second-order section is exactly how the
cascade of the Intermediate course is designed: read $\omega_0$ and $Q$ off the
pole location, build a stage. **Design flows from geometry to circuit.**

**Next:** realising filters with switches and capacitors.
