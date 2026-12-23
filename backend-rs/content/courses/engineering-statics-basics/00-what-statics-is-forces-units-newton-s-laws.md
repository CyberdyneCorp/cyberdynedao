
# What statics is: forces, units & Newton's laws

**Statics** is the branch of mechanics that studies bodies in **equilibrium** —
at rest or moving with constant velocity, so the net force and net moment on them
are zero. It is the foundation of structural and machine design: before a beam,
truss or bracket can be sized, the internal forces it carries must be found.

A **force** is a vector with magnitude, direction and point of application,
measured in **newtons** ($1\ \text{N} = 1\ \text{kg}\cdot\text{m/s}^2$).
Newton's three laws govern statics: (1) a body stays at rest unless acted on by a
net force; (2) $\mathbf{F} = m\,\mathbf{a}$; and (3) every action has an equal,
opposite reaction. In statics $\mathbf{a} = 0$, so Newton's second law collapses
to the equilibrium condition $\sum \mathbf{F} = 0$.

Weight is the gravitational force $W = m g$, with $g \approx 9.81\ \text{m/s}^2$.
Doubling a mass doubles its weight — a strictly linear relation:

```plot
{"title": "Weight vs mass (W = m g)", "xLabel": "mass m (kg)", "yLabel": "weight W (N)", "xRange": [0, 100], "yRange": [0, 1000], "grid": true, "functions": [{"expr": "9.81*x", "label": "W = 9.81 m", "color": "#2563eb"}]}
```

The statics workflow is the same on every problem:

```mermaid
flowchart LR
  A["Identify body"] --> B["Draw free-body diagram"]
  B --> C["Apply equilibrium: sum F = 0, sum M = 0"]
  C --> D["Solve for unknown forces"]
```

**Next:** representing forces as vectors and resolving them into components.
