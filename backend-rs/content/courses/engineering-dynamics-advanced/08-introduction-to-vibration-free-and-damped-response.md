
# Introduction to vibration: free and damped response

A mass on a spring with viscous damping obeys $m\ddot x+c\dot x+kx=0$. Define the **natural frequency** $\omega_n=\sqrt{k/m}$ and **damping ratio** $\zeta=\frac{c}{2\sqrt{km}}$. The response type follows $\zeta$:

- $\zeta=0$: undamped, pure sinusoid at $\omega_n$.
- $0<\zeta<1$: **underdamped**, decaying oscillation at $\omega_d=\omega_n\sqrt{1-\zeta^2}$.
- $\zeta=1$: critically damped, fastest non-oscillating return.
- $\zeta>1$: overdamped, slow non-oscillating return.

The **logarithmic decrement** $\delta=\ln(x_n/x_{n+1})=\frac{2\pi\zeta}{\sqrt{1-\zeta^2}}$ lets you measure $\zeta$ from a decaying experimental trace.

```python
import numpy as np
from scipy.integrate import solve_ivp
m, k, zeta = 1.0, 100.0, 0.1
wn = np.sqrt(k/m); c = 2*zeta*np.sqrt(k*m)
rhs = lambda t, y: [y[1], -(c*y[1] + k*y[0])/m]
sol = solve_ivp(rhs, [0, 4], [0.05, 0], max_step=0.005)
print(f"wn={wn:.1f} rad/s, wd={wn*np.sqrt(1-zeta**2):.1f} rad/s")
```

```plot
{"title": "Underdamped free response (zeta=0.1)", "xLabel": "t (s)", "yLabel": "x (normalized)", "xRange": [0,12], "yRange": [-1,1], "grid": true, "functions": [{"expr": "exp(-0.2*x)*cos(3*x)", "label": "x = e^{-zeta wn t} cos(wd t)", "color": "#dc2626"}]}
```

**Next:** driving the system and chasing resonance.
