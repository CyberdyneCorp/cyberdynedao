
# What a multibody simulation computes

Given bodies, joints and forces, a simulator builds the **equations of motion** and marches them forward in time. Conceptually it repeats three steps each time step: (1) evaluate all forces at the current state, (2) solve for accelerations consistent with the joint constraints, (3) integrate accelerations to update velocities and positions. The output is a trajectory plus joint reactions.

Tools you will meet: general-purpose multibody packages (MSC Adams, Simscape Multibody, MBDyn), robotics dynamics libraries (Pinocchio, RBDL, MuJoCo, Drake), and DIY code in Python/MATLAB for learning. They differ mainly in how they *formulate* the constraints — a topic we open in the Intermediate course.

A first taste in code: integrate a simple pendulum (one body, one revolute joint to ground) with SciPy. The angle $\theta$ obeys $\ddot\theta=-(g/L)\sin\theta$.

```python
import numpy as np
from scipy.integrate import solve_ivp
g, L = 9.81, 1.0
rhs = lambda t, y: [y[1], -(g/L)*np.sin(y[0])]
sol = solve_ivp(rhs, [0, 10], [np.deg2rad(60), 0.0], max_step=0.01)
print(f"final angle {np.rad2deg(sol.y[0,-1]):.1f} deg, steps {sol.t.size}")
```

```plot
{"title": "Simple pendulum small-angle response (wn=sqrt(g/L))", "xLabel": "t (s)", "yLabel": "theta (rad)", "xRange": [0,8], "yRange": [-1,1], "grid": true, "functions": [{"expr": "1.047*cos(3.13*x)", "label": "theta(t) small-angle", "color": "#dc2626"}]}
```

**Next:** formalize joints as algebraic constraints in the Intermediate course.
