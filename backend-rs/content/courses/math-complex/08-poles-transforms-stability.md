# Poles, transforms & stability

The **Laplace transform** sends a time signal to a function of complex $s$; the
**Fourier transform** is the special case $s = i\omega$ (the imaginary axis). A
system's behaviour is captured by the **poles** of its transfer function — the
roots of the denominator in the complex plane.

The position of a pole $s = \sigma + i\omega$ decides everything: the time
response is $e^{\sigma t}\cos(\omega t)$, so the **real part $\sigma$ sets
stability**. Slide $\sigma$ across zero:

```plot
{"title": "A pole's real part σ decides stability", "xLabel": "time", "yLabel": "response", "xRange": [0, 10], "yRange": [-2.5, 2.5], "animate": {"param": "t", "range": [0, 10], "label": "time"}, "controls": [{"name": "sig", "range": [-1, 0.5], "value": -0.3, "label": "pole real part σ"}], "functions": [{"expr": "exp(sig*x)*cos(3*x)", "label": "e^{σt} cos(ωt)", "color": "#2563eb"}], "points": [{"xExpr": "t", "yExpr": "exp(sig*t)*cos(3*t)", "color": "#dc2626", "size": 6, "trail": true}]}
```

- $\sigma < 0$ (left half-plane) → the response **decays**: **stable**.
- $\sigma > 0$ (right half-plane) → it **grows**: **unstable**.
- $\sigma = 0$ (imaginary axis) → pure oscillation (the Fourier boundary).

This is the heart of **control theory** and **filter design**: place the poles in
the left half-plane and the system is stable; the imaginary axis is exactly where
Laplace meets Fourier.

**Next:** explore the complex plane in code.
