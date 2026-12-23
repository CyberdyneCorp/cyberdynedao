# The z-transform & difference equations

For **discrete** systems, the **z-transform** plays Laplace's role:

$$X(z) = \sum_{n=0}^{\infty} x[n]\,z^{-n}.$$

A digital filter is a **difference equation** — each output sample from past
inputs and outputs:

$$y[n] = \sum_{k} b_k\,x[n-k] - \sum_{k\ge 1} a_k\,y[n-k],$$

whose transfer function is

$$H(z) = \frac{b_0 + b_1 z^{-1} + \dots}{1 + a_1 z^{-1} + \dots}.$$

## Stability flips to a circle

Where CT stability was "left half-plane", DT stability is **all poles inside
the unit circle** $|z| < 1$.

```plot
{"title": "z-plane: unit circle; poles inside = stable", "xLabel": "Re(z)", "yLabel": "Im(z)", "xRange": [-1.5, 1.5], "yRange": [-1.5, 1.5], "grid": true, "parametric": [{"x": "cos(t)", "y": "sin(t)", "range": [0, 6.2832], "label": "unit circle", "color": "#94a3b8"}], "points": [{"x": 0.6, "y": 0.5, "label": "pole (stable)", "color": "#16a34a", "size": 9}, {"x": 0.6, "y": -0.5, "label": "pole", "color": "#16a34a", "size": 9}]}
```

```matlab
b = [1 0]; a = [1 -0.6];         % y[n] = x[n] + 0.6 y[n-1]
y = filter(b, a, x);             % run the difference equation
```

```python
# y[n] = x[n] + 0.6 y[n-1], implemented directly:
import numpy as np
y = np.zeros_like(x)
for n in range(len(x)):
    y[n] = x[n] + (0.6*y[n-1] if n > 0 else 0)
```

**Next:** how a filter treats each frequency — the frequency response.
