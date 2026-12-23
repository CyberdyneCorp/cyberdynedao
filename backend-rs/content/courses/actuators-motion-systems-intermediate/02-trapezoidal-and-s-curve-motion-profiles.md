
# Trapezoidal and S-curve motion profiles

A **motion profile** is the planned velocity-versus-time the controller will
track. The simplest is the **trapezoidal** profile: accelerate at constant $a$,
cruise at constant $v$, decelerate at $-a$. It is time-optimal under a fixed
acceleration limit, but its instantaneous jump in acceleration produces infinite
**jerk** $\dot a$, which excites vibration and stresses gear teeth.

The **S-curve** profile ramps acceleration smoothly (bounded jerk), trading a
little extra move time for far less vibration and audible noise — essential for
precision and high-throughput machines.

```plot
{"title": "Trapezoidal velocity profile", "xLabel": "time (s)", "yLabel": "velocity", "xRange": [0,4], "yRange": [0,1.2], "grid": true, "functions": [{"expr": "x", "label": "accel", "color": "#16a34a"}, {"expr": "1", "label": "cruise", "color": "#2563eb"}, {"expr": "4-x", "label": "decel", "color": "#dc2626"}]}
```

```python
import numpy as np

def trapezoid(dist, vmax, amax, dt=1e-3):
    ta = vmax / amax                       # time to reach vmax
    da = 0.5 * amax * ta**2                # distance during accel
    if 2*da > dist:                        # triangular: never reach vmax
        ta = np.sqrt(dist / amax); vmax = amax*ta; da = dist/2
    tc = (dist - 2*da) / vmax              # cruise time
    T = 2*ta + tc
    t = np.arange(0, T, dt)
    v = np.clip(amax*np.minimum(t, T-t), 0, vmax)
    return t, v

t, v = trapezoid(dist=1.0, vmax=0.5, amax=1.0)
print("move time (s):", t[-1], " peak v:", v.max())
```

Bounding jerk also keeps the *required motor torque* continuous, avoiding the
current spikes a pure trapezoid demands at the corners.

**Next:** inertia matching and reflected load.
