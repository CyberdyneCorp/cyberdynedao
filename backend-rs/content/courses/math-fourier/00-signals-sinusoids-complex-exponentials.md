# Signals, sinusoids & complex exponentials

A **signal** is a value that varies over time (or space). The building block is
the **sinusoid**:

$$x(t) = A\,\cos(\omega t + \varphi),$$

with **amplitude** $A$, **angular frequency** $\omega = 2\pi f$, and **phase**
$\varphi$. The deep idea — **Euler's formula** — packs cosine and sine into one
rotating complex exponential:

$$e^{i\theta} = \cos\theta + i\sin\theta.$$

So a sinusoid is the shadow (real part) of a vector — a **phasor** — spinning at
rate $\omega$. Press **Play**: the phasor rotates…

```plot
{"title": "A phasor e^{iωt} rotating", "equal": true, "xRange": [-1.3, 1.3], "yRange": [-1.3, 1.3], "animate": {"param": "t", "range": [0, 6.283], "label": "ωt"}, "controls": [{"name": "w", "range": [1, 4], "value": 1, "step": 1, "label": "cycles"}], "parametric": [{"x": "cos(s)", "y": "sin(s)", "param": "s", "range": [0, 6.283], "color": "#cbd5e1", "label": "unit circle"}], "vectors": [{"xExpr": "cos(w*t)", "yExpr": "sin(w*t)", "from": [0, 0], "label": "e^{iωt}", "color": "#dc2626"}]}
```

…and its horizontal shadow traces a cosine:

```plot
{"title": "Its real part is a cosine", "xLabel": "t", "yLabel": "cos(ωt)", "xRange": [0, 6.283], "yRange": [-1.2, 1.2], "animate": {"param": "t", "range": [0, 6.283], "label": "ωt"}, "controls": [{"name": "w", "range": [1, 4], "value": 1, "step": 1, "label": "cycles"}], "functions": [{"expr": "cos(w*x)", "label": "cos(ωt)", "color": "#2563eb"}], "points": [{"xExpr": "t", "yExpr": "cos(w*t)", "color": "#dc2626", "size": 6, "trail": true}]}
```

Phasors turn calculus on sinusoids into simple algebra — the reason all of AC
circuits, audio and communications is written in complex exponentials.

**Next:** building *any* periodic signal from sinusoids.
