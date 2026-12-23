
# Time-optimal jerk-limited trajectories

Beyond the textbook trapezoid lies **constrained time-optimal** planning: find
the fastest motion subject to bounds on velocity, acceleration *and* jerk, plus
the actuator's true torque-speed curve. With jerk bounded, the velocity profile
becomes a **7-segment S-curve**; with the full torque-speed envelope it becomes
a numerically optimized profile.

The general form is an optimal control problem solved by direct collocation:

$$\min_{u(\cdot),T} T \quad \text{s.t. } \dot{x}=f(x,u),\ |u|\le u_\max,\ |\dot a|\le j_\max$$

```python
import numpy as np
from scipy.optimize import minimize

# Jerk-limited point-to-point: minimize move time T with bounded a, j.
amax, jmax, dist = 5.0, 30.0, 1.0
def move_time(p):
    tj, ta = p                      # jerk-phase, accel-phase durations
    a = jmax*tj
    v = a*(tj+ta)                   # peak velocity reached
    d = v*(2*tj+ta)                 # distance over accel+decel (symmetric)
    pen = 1e3*(max(0,a-amax)**2 + (d-dist)**2)
    return 2*(2*tj+ta) + pen
r = minimize(move_time, [0.1,0.1], bounds=[(1e-3,1),(0,1)])
print("optimal jerk/accel phase times:", r.x)
```

```plot
{"title": "S-curve acceleration (bounded jerk) vs trapezoid", "xLabel": "time (s)", "yLabel": "acceleration", "xRange": [0,4], "yRange": [-1.3,1.3], "grid": true, "functions": [{"expr": "sin(x)", "label": "S-curve accel (smooth)", "color": "#16a34a"}]}
```

The optimization converges quickly once warm-started near the analytic S-curve:

```plot
{"title": "Optimizer cost convergence", "xLabel": "iteration", "yLabel": "cost (norm)", "xRange": [0,12], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "cost", "color": "#2563eb"}]}
```

**Next:** input shaping and resonance suppression.
