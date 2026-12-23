
# Optimization-based actuator sizing

Classical sizing checks one candidate motor/gearbox against RMS and peak torque.
**Optimization-based sizing** instead searches the catalog (and the gear ratio)
to minimize an objective — mass, cost or energy — subject to those same physical
constraints, often jointly with the trajectory (**co-design**).

A mixed continuous/discrete formulation:

$$\min_{N,\,\text{motor}} \; \text{cost} \quad \text{s.t.}\ \tau_\text{rms}(N)\le \tau_\text{cont},\ \tau_\text{peak}(N)\le \tau_\text{pk},\ J_\text{ratio}\le 10$$

```python
import numpy as np
from scipy.optimize import minimize_scalar

J_load, J_motor, tau_cont, F = 2e-3, 1e-4, 1.2, 200.0
def reflected_torque(N):
    J = J_motor + J_load/N**2          # total inertia at motor
    a = 50.0                            # demanded accel (rad/s^2 at load)
    return J*a*N + F*0.005/(2*np.pi*N)  # accel + screw load torque
res = minimize_scalar(reflected_torque, bounds=(1, 30), method='bounded')
print(f"optimal ratio N* = {res.x:.1f}, motor torque = {res.fun:.3f} N*m")
```

The cost surface over gear ratio is convex with a clear optimum — the same
U-shape from inertia matching, now scored by motor torque:

```plot
{"title": "Sizing objective vs gear ratio", "xLabel": "gear ratio N", "yLabel": "motor torque (N*m)", "xRange": [1,30], "yRange": [0,2], "grid": true, "functions": [{"expr": "0.01*x + 1.5/x", "label": "objective (accel + load)", "color": "#2563eb"}]}
```

**Co-design** goes further: by optimizing the trajectory and the actuator
*together* you can shrink the motor, because a gentler profile lowers
$\tau_\text{peak}$ — a 20–40% mass saving is common in legged robots and drones.

**Next:** a precision nano-positioning case study.
