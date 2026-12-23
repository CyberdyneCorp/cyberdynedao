
# Damping and the decay of free vibration

Re-introduce the damper. The character of the free response depends entirely on $\zeta$:

- **Underdamped** ($0<\zeta<1$): oscillation inside a decaying envelope, $x(t)=Xe^{-\zeta\omega_n t}\cos(\omega_d t-\phi)$, with **damped natural frequency** $\omega_d=\omega_n\sqrt{1-\zeta^2}$. Most machines live here.
- **Critically damped** ($\zeta=1$): returns to equilibrium fastest with no overshoot.
- **Overdamped** ($\zeta>1$): sluggish, non-oscillatory return.

The decaying envelope $e^{-\zeta\omega_n t}$ tells you how fast energy bleeds off. A practical measure is the **logarithmic decrement** $\delta=\ln\frac{x_i}{x_{i+1}}=\dfrac{2\pi\zeta}{\sqrt{1-\zeta^2}}$, found by reading the ratio of successive peaks — the standard way to estimate damping from a measured ring-down.

```plot
{"title": "Underdamped ring-down with envelope", "xLabel": "t (s)", "yLabel": "x", "xRange": [0,12], "yRange": [-1,1], "grid": true, "functions": [{"expr": "exp(-0.25*x)*cos(3*x)", "label": "x(t)", "color": "#2563eb"}, {"expr": "exp(-0.25*x)", "label": "envelope", "color": "#dc2626"}]}
```

```python
import numpy as np
# estimate zeta from two successive peaks
x1, x2 = 0.80, 0.52            # measured peak amplitudes
delta = np.log(x1/x2)          # log decrement
zeta = delta/np.sqrt(4*np.pi**2 + delta**2)
print(f"log decrement={delta:.3f}, zeta={zeta:.3f}")
```

**Next:** how the world pushes systems into forced vibration.
