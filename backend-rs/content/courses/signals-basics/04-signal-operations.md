# Signal operations

You transform signals by operating on the **amplitude** or the **time axis**.

- **Amplitude scaling:** $y(t) = c\,x(t)$ (volume knob).
- **Time shift:** $y(t) = x(t - t_0)$ — shift **right** (delay) for $t_0 > 0$.
- **Time scaling:** $y(t) = x(a t)$ — $a>1$ speeds up / compresses.
- **Time reversal:** $y(t) = x(-t)$ — play it backwards.

Watch a shift and a reversal of the same pulse:

```plot
{"title": "Original vs shifted vs reversed", "xLabel": "t", "yLabel": "x(t)", "xRange": [-3, 5], "yRange": [-0.2, 1.2], "grid": true, "functions": [{"expr": "exp(-(x-1)^2)", "label": "x(t)", "color": "#2563eb"}, {"expr": "exp(-(x-3)^2)", "label": "x(t-2) delay", "color": "#dc2626"}, {"expr": "exp(-(x+1)^2)", "label": "x(-t) reversed-ish", "color": "#16a34a"}]}
```

## The order matters

For $y(t) = x(a t - t_0)$, **shift then scale** — it's $x(a(t - t_0/a))$. Getting
the order wrong is the classic exam mistake.

```matlab
t = -3:0.01:5;
x = exp(-(t-1).^2);
y = exp(-((t-2)-1).^2);          % x(t-2): delay by 2
```

```python
import numpy as np
t = np.arange(-3, 5, 0.01)
x = np.exp(-(t-1)**2)
y = np.exp(-((t-2)-1)**2)         # x(t-2): delay by 2
```

**Next:** crossing from the continuous world to the discrete one — sampling.
