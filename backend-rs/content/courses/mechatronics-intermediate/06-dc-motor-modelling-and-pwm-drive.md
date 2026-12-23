
# DC motor modelling and PWM drive

The DC motor is the workhorse actuator, and it has a clean linear model. Electrically, the armature obeys
$$V = R\,i + L\frac{di}{dt} + k_e\,\omega,$$
and mechanically Newton gives
$$J\frac{d\omega}{dt} = k_t\,i - b\,\omega - \tau_L,$$
with torque constant $k_t$, back-EMF constant $k_e$ (equal in SI), inertia $J$, damping $b$. Neglecting $L$ (electrical time constant is fast), the speed response to a step voltage is first order with time constant $\tau_m=RJ/(k_t k_e + Rb)$.

```plot
{"title": "Motor speed step response (first order)", "xLabel": "t (s)", "yLabel": "omega (normalised)", "xRange": [0,5], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "1 - exp(-x/0.8)", "label": "omega(t) = K(1 - e^-t/tau)", "color": "#2563eb"}]}
```

A **PWM + H-bridge** drives it: duty cycle sets average voltage $\bar V=D\,V_{cc}$ and the H-bridge gives direction (and braking). Below, SciPy integrates the full two-state model.

```python
import numpy as np
from scipy.integrate import solve_ivp
R,L,ke,kt,J,b = 1.0,0.5e-3,0.01,0.01,1e-4,1e-5
V = 12.0
def motor(t, x):
    i, w = x
    di = (V - R*i - ke*w)/L
    dw = (kt*i - b*w)/J
    return [di, dw]
sol = solve_ivp(motor, [0,0.5], [0,0], max_step=1e-4)
print(f"steady-state speed ~ {sol.y[1,-1]:.0f} rad/s")
```

**Next:** closing the loop with a digital PID controller.
