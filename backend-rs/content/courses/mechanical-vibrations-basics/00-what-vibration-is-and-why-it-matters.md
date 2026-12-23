
# What vibration is and why it matters

**Vibration** is the oscillatory motion of a system about an equilibrium position. It appears everywhere in engineering: an engine on its mounts, a bridge under traffic, a hard-disk read head, a turbine blade. Sometimes we exploit it (ultrasonic cleaners, vibratory feeders, MEMS resonators); far more often we fight it, because oscillating stress drives **fatigue**, noise and loss of precision.

Three ingredients let a system vibrate: **inertia** (mass $m$, stores kinetic energy), **elasticity** (stiffness $k$, stores potential energy), and **energy dissipation** (damping $c$, removes energy). The canonical model that captures all three is the single-degree-of-freedom (SDOF) spring-mass-damper.

A **degree of freedom (DOF)** is an independent coordinate needed to describe the configuration. A mass sliding on a rail is 1-DOF; a rigid body in a plane is 3-DOF. Counting DOFs sets the number of natural frequencies a system has.

```mermaid
flowchart LR
  A[Energy source] --> B[Inertia: mass m]
  B --> C[Elasticity: stiffness k]
  C --> D[Damping: c]
  D -->|dissipates| E[Heat]
  C -->|stores/returns| B
```

```plot
{"title": "A lightly damped free vibration", "xLabel": "t (s)", "yLabel": "x (mm)", "xRange": [0,10], "yRange": [-1,1], "grid": true, "functions": [{"expr": "exp(-0.2*x)*cos(3*x)", "label": "x(t)", "color": "#2563eb"}]}
```

**Next:** the spring-mass-damper model in equations.
