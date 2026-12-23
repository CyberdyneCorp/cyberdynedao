# Manipulator dynamics

Kinematics ignores mass; **dynamics** asks what **torques** move the arm. Every manipulator obeys the same matrix equation of motion:

$$\mathbf M(\mathbf q)\,\ddot{\mathbf q} + \mathbf C(\mathbf q,\dot{\mathbf q})\,\dot{\mathbf q} + \mathbf g(\mathbf q) = \boldsymbol\tau,$$

where $\mathbf M$ is the (configuration-dependent) **inertia matrix**, $\mathbf C$ captures **Coriolis & centrifugal** effects, $\mathbf g$ is **gravity**, and $\boldsymbol\tau$ are the joint torques. It's derived exactly like the quadrotor EOM in the Physics track — Newton-Euler or Lagrange.

Gravity alone is already nonlinear: a single link held out horizontally needs torque $\tau = m g \ell \cos\theta$, swinging like a pendulum if you let go. Press **Play** to watch an undriven link fall and swing under gravity:

```plot
{"title": "An undriven link swinging under gravity", "equal": true, "grid": true, "xRange": [-1.8, 1.8], "yRange": [-1.8, 0.6], "animate": {"param": "t", "range": [0, 6.283], "label": "time"}, "parametric": [{"x": "u*1.5*sin(1.1*cos(t))", "y": "-u*1.5*cos(1.1*cos(t))", "param": "u", "range": [0, 1], "color": "#0891b2", "label": "link"}], "points": [{"x": 0, "y": 0, "color": "#111827", "size": 6, "label": "joint"}, {"xExpr": "1.5*sin(1.1*cos(t))", "yExpr": "-1.5*cos(1.1*cos(t))", "color": "#dc2626", "size": 8, "label": "mass", "trail": true}]}
```

Dynamics is what you need to **size motors**, **simulate** the robot, and build **model-based controllers** that feed-forward the exact torques a motion needs.

**Next:** planning smooth motions — trajectory generation.