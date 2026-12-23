
# Modeling the actuator dynamics

To control or size an actuator you need its **dynamic model**. A DC/PMSM (in the
d-q frame) reduces to two coupled equations — one electrical, one mechanical:

$$L\frac{di}{dt} = V - Ri - k_e\omega \qquad J\frac{d\omega}{dt} = k_t i - b\omega - \tau_L$$

Here $L,R$ are winding inductance and resistance, $J$ the total inertia, $b$ the
viscous friction and $\tau_L$ the load torque. The two natural time constants —
electrical $\tau_e = L/R$ (milliseconds) and mechanical
$\tau_m = JR/(k_t k_e)$ (tens of ms) — usually differ by an order of magnitude,
which is what lets us design the current loop and speed loop separately.

```python
import numpy as np
from scipy.integrate import solve_ivp

R, L, kt, ke, J, b = 1.0, 1e-3, 0.05, 0.05, 1e-4, 1e-5
V, tau_L = 24.0, 0.0  # step voltage, no load

def motor(t, x):
    i, w = x
    di = (V - R*i - ke*w) / L
    dw = (kt*i - b*w - tau_L) / J
    return [di, dw]

sol = solve_ivp(motor, [0, 0.1], [0, 0], max_step=1e-4)
print("steady speed (rad/s):", sol.y[1, -1])  # -> ~ V/ke
```

```plot
{"title": "Speed step response of the DC motor model", "xLabel": "time (ms)", "yLabel": "speed (frac of final)", "xRange": [0,60], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1 - exp(-x/12)", "label": "first-order rise, tau_m=12ms", "color": "#2563eb"}]}
```

Linearizing and taking the Laplace transform gives the speed-to-voltage transfer
function — the basis for tuning the loops you will design later.

**Next:** trapezoidal and S-curve motion profiles.
