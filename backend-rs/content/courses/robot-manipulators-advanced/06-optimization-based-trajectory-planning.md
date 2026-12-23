
# Optimization-based trajectory planning

Beyond fitting polynomials, modern planners **optimize** a whole trajectory
against an objective subject to the robot's dynamics and constraints — collision
avoidance, joint/torque limits, minimum time or minimum energy. This is a
**trajectory optimization** (optimal control) problem, usually solved by **direct
collocation** (discretize states/controls, hand to an NLP solver like IPOPT) or
sampling-based methods (RRT*, then smooth).

A minimum-effort point-to-point form:

$$\min_{q(\cdot),\tau(\cdot)} \int_0^T \|\tau\|^2\,dt \quad \text{s.t. } M\ddot q + C\dot q + g = \tau,\ q\in[q_-,q_+],\ |\tau|\le\tau_\max$$

```python
import numpy as np
from scipy.optimize import minimize

# Minimum-jerk 1-DoF move via free interior knots (toy collocation)
T, n = 1.0, 21
t = np.linspace(0, T, n)
q0, qf = 0.0, 1.0
def cost(qmid):
    q = np.concatenate(([q0], qmid, [qf]))
    jerk = np.diff(q, 3)                      # 3rd difference ~ jerk
    return np.sum(jerk**2)
x0 = np.linspace(q0, qf, n)[1:-1]
res = minimize(cost, x0, method="L-BFGS-B")
print("min-jerk cost:", round(res.fun, 4))
```

A solver started from a feasible guess drives the cost down fast, then refines —
the typical optimization convergence curve:

```plot
{"title": "Trajectory-optimizer cost vs iteration", "xLabel": "iteration", "yLabel": "cost (norm)", "xRange": [0,15], "yRange": [0,1.1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "objective", "color": "#2563eb"}]}
```

For obstacle-rich scenes, planners like **CHOMP**, **STOMP** and **TrajOpt** fold
a collision-cost gradient into the same machinery, deforming an initial path out
of collision while keeping it smooth.

**Next:** learning-based manipulator control.
