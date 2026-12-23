
# Flexible multibody dynamics

Real links bend; lightweight robots, wind-turbine blades and spacecraft booms must model **flexibility**. The dominant method is the **floating frame of reference (FFR)** formulation: a body's motion splits into large rigid-body motion of a moving frame plus small elastic deformation expressed in that frame, usually via a reduced set of **modal coordinates** (a Craig-Bampton component-mode synthesis from an FE model).

For large deformation (cables, very slender beams), the **Absolute Nodal Coordinate Formulation (ANCF)** uses global position and slope coordinates and yields a *constant* mass matrix at the cost of nonlinear elastic forces. The trade-off: FFR is efficient for small strain and high frequency content; ANCF excels at geometric nonlinearity.

Flexibility adds many stiff, lightly damped modes — exactly the case demanding the implicit, numerically-damped integrators (generalized-$\alpha$, HHT) from the Intermediate course.

```mermaid
flowchart LR
  A[Flexible body] --> B[FFR: rigid frame + modal coords]
  A --> C[ANCF: absolute nodal pos + slopes]
  B --> D[Reduced modes from FE - Craig-Bampton]
  C --> E[Constant mass matrix, nonlinear elastic forces]
  D --> F[Needs implicit damped integrator]
  E --> F
```

```plot
{"title": "Tip response: rigid vs first elastic mode added", "xLabel": "t (s)", "yLabel": "tip deflection (norm.)", "xRange": [0,10], "yRange": [-1,1], "grid": true, "functions": [{"expr": "0.6*cos(0.8*x)", "label": "rigid-body sway", "color": "#2563eb"}, {"expr": "0.6*cos(0.8*x) + 0.3*exp(-0.2*x)*cos(4*x)", "label": "with elastic mode", "color": "#dc2626"}]}
```

**Next:** what happens when bodies touch — contact and friction.
