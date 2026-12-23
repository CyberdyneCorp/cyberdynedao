
# Forced vibration, resonance and design optimization

Drive the oscillator harmonically, $m\ddot x+c\dot x+kx=F_0\cos\omega t$. The steady-state amplitude follows the **frequency response** (magnification factor) in terms of the frequency ratio $r=\omega/\omega_n$:
$$M=\frac{X}{F_0/k}=\frac{1}{\sqrt{(1-r^2)^2+(2\zeta r)^2}}.$$
At **resonance** ($r\approx 1$) the response peaks; with light damping it can be many times the static deflection — the failure mode behind the Tacoma Narrows and countless machine mounts. Adding damping flattens and lowers the peak. For **vibration isolation**, mount machinery so $r>\sqrt2$, where transmissibility drops below one.

A modern design loop treats $\zeta$ (or mount stiffness) as a decision variable and *optimizes* a cost — e.g. minimize peak transmissibility subject to a static-deflection limit — with `scipy.optimize`. This is also where surrogate models and Bayesian optimization (e.g. `scikit-optimize`) replace expensive FE/multibody runs in the loop.

```python
import numpy as np
from scipy.optimize import minimize_scalar
def peak_mag(zeta):
    r = np.linspace(0.1, 2.5, 600)
    M = 1/np.sqrt((1-r**2)**2 + (2*zeta*r)**2)
    return M.max()
res = minimize_scalar(peak_mag, bounds=(0.05, 1.0), method="bounded")
print(f"zeta minimizing peak magnification: {res.x:.2f} -> peak {res.fun:.2f}")
```

```plot
{"title": "Frequency response magnification (zeta=0.1)", "xLabel": "frequency ratio r = w/wn", "yLabel": "magnification M", "xRange": [0,2.5], "yRange": [0,6], "grid": true, "functions": [{"expr": "1/sqrt((1-x^2)^2 + (0.2*x)^2)", "label": "M(r)", "color": "#2563eb"}]}
```

**Next:** you have spanned particles to vibrating rigid bodies — pair this with the Control and Robotics tracks.
