
# Joint-space trajectory generation

Commanding a joint to jump to a target angle would demand infinite velocity. A
**trajectory** is a smooth time function $q(t)$ that moves between waypoints while
respecting velocity and acceleration limits. The simplest smooth point-to-point
move is a **cubic polynomial** with zero end velocities:

$$q(t) = q_0 + 3\Delta\frac{t^2}{T^2} - 2\Delta\frac{t^3}{T^3}, \quad \Delta=q_f-q_0$$

Its velocity is a parabola (peak at mid-move) and acceleration is linear. A
**quintic** (5th-order) polynomial additionally zeroes the end accelerations,
giving continuous, jerk-friendlier motion; **trapezoidal velocity** profiles are
used when a constant-speed cruise phase is wanted.

```python
import numpy as np

def cubic(q0, qf, T, t):
    d = qf - q0
    s = 3*(t/T)**2 - 2*(t/T)**3          # normalized 0 -> 1
    sd = (6*t/T**2 - 6*t**2/T**3)        # velocity scaling
    return q0 + d*s, d*sd

t = np.linspace(0, 1, 100)
q, qd = cubic(0.0, np.pi/2, 1.0, t)
print("peak joint speed (rad/s):", round(qd.max(), 3))  # at t = T/2
```

```plot
{"title": "Cubic joint trajectory: position s(t) and velocity", "xLabel": "time (normalized t/T)", "yLabel": "value (normalized)", "xRange": [0,1], "yRange": [0,1.6], "grid": true, "functions": [{"expr": "3*x^2 - 2*x^3", "label": "position s(t)", "color": "#2563eb"}, {"expr": "6*x - 6*x^2", "label": "velocity (norm)", "color": "#dc2626"}]}
```

For multi-segment paths the controller fits **splines** through the waypoints so
velocity and acceleration stay continuous at each knot, avoiding the torque
spikes a piecewise plan would cause.

**Next:** resolved-rate velocity control.
