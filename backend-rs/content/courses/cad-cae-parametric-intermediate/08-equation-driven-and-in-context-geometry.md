
# Equation-driven and in-context geometry

Many CAD tools accept **equation-driven curves**: a profile defined by an
explicit $y=f(x)$ or a parametric pair $x(t), y(t)$. This is how you model a cam
profile, a turbine-blade camber line, an Archimedean spiral or an involute gear
tooth precisely rather than approximating with arcs.

For example, an **involute** — the standard gear-tooth flank — is the parametric
curve traced by unwinding a string from a base circle of radius $r_b$:

$$x(t) = r_b\,(\cos t + t\,\sin t), \qquad y(t) = r_b\,(\sin t - t\,\cos t).$$

A simple sinusoidal cam-displacement profile (rise as a smooth function of angle)
shows the idea of geometry from an equation:

```plot
{"title": "Equation-driven cam displacement vs cam angle", "xLabel": "cam angle (rad)", "yLabel": "follower lift (mm)", "xRange": [0, 6.28], "yRange": [0, 20], "grid": true, "functions": [{"expr": "10*(1 - cos(x))", "label": "lift = 10(1 - cos theta)", "color": "#2563eb"}]}
```

```python
import numpy as np

# Sample an involute tooth flank, then export points to drive a CAD spline
r_b = 20.0                              # base-circle radius (mm)
t = np.linspace(0, 1.2, 30)            # roll angle (rad)
x = r_b * (np.cos(t) + t * np.sin(t))
y = r_b * (np.sin(t) - t * np.cos(t))
pts = np.column_stack([x, y])
print(pts.shape, pts[0].round(2))      # (30, 2) [20. 0.]
```

**In-context** geometry is the assembly-level twin: a feature on one part is
sketched against the live geometry of a neighbour (a gasket that follows a flange
face). It guarantees fit but creates an external reference, so use it
deliberately and break the link once the interface is frozen.

```mermaid
flowchart LR
  EQ["Equation y=f(x) or x(t),y(t)"] --> CURVE["Exact curve - cam, involute, spiral"]
  CURVE --> FEAT["Feature - extrude / sweep"]
  CTX["Neighbour geometry"] -.->|"in-context ref"| FEAT
```

**Next:** turning a CAD model into a mesh a solver can use.
