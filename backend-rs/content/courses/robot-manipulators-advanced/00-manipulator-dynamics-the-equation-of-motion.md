
# Manipulator dynamics: the equation of motion

Kinematics says *where*; **dynamics** says what **torques** produce a motion. The
rigid-body equation of motion of an $n$-joint manipulator is:

$$M(q)\ddot q + C(q,\dot q)\dot q + g(q) = \tau$$

- $M(q)$ — the configuration-dependent **mass/inertia matrix** (symmetric,
  positive-definite),
- $C(q,\dot q)\dot q$ — **Coriolis and centrifugal** terms (velocity-coupled),
- $g(q)$ — **gravity** torques,
- $\tau$ — actuator joint torques.

This couples every joint to every other: accelerating the shoulder pushes the
elbow. Two computational routes exist — the **Lagrangian** (energy-based, good for
deriving symbolic $M,C,g$) and the **recursive Newton-Euler algorithm (RNEA)**,
an $O(n)$ outward-inward sweep that is the workhorse for real-time inverse
dynamics.

```mermaid
flowchart LR
    Q[q, qdot, qddot] --> OUT[Outward: velocities & accels base->tip]
    OUT --> FRC[Forces/moments at each link]
    FRC --> IN[Inward: sum forces tip->base]
    IN --> TAU[joint torques tau]
```

```python
import numpy as np

# Gravity torque of a 2R arm (point masses m at link ends, lengths l)
def gravity_2r(q, m1, m2, l1, l2, g=9.81):
    t1, t12 = q[0], q[0] + q[1]
    g1 = (m1+m2)*g*l1*np.cos(t1) + m2*g*l2*np.cos(t12)
    g2 = m2*g*l2*np.cos(t12)
    return np.array([g1, g2])

print(np.round(gravity_2r([0.0, 0.0], 1, 1, 1, 1), 2))  # max gravity, arm level
```

```plot
{"title": "Shoulder gravity torque vs arm angle (2R, level=worst)", "xLabel": "shoulder angle (rad)", "yLabel": "gravity torque (N*m)", "xRange": [0,3.14], "yRange": [-30,30], "grid": true, "functions": [{"expr": "29.4*cos(x)", "label": "g1(theta1)", "color": "#2563eb"}]}
```

The structure $M,C,g$ is what every model-based controller in this course exploits.

**Next:** computed-torque control.
