
# Joints and the constraints they impose

A **joint** is an idealized connection that *allows* some relative motion and *forbids* the rest. Each forbidden motion is a **constraint** that removes degrees of freedom. The forbidden directions are exactly where the joint can carry a **reaction** force or torque.

Common lower-pair joints and the DOF they *permit* between two spatial bodies:

- **Revolute (pin/hinge):** 1 DOF (rotation about one axis). Removes 5.
- **Prismatic (slider):** 1 DOF (translation along one axis). Removes 5.
- **Cylindrical:** 2 DOF (rotate and slide on one axis).
- **Spherical (ball):** 3 DOF (pure rotation).
- **Planar:** 3 DOF; **fixed (weld):** 0 DOF.

In 2D a revolute joint removes 2 DOF (it ties the two contact points together), while a prismatic joint removes 2 as well (fixing one translation and the relative angle).

```mermaid
flowchart LR
  A[Two bodies] --> B[Revolute: 1 DOF]
  A --> C[Prismatic: 1 DOF]
  A --> D[Spherical: 3 DOF]
  A --> E[Fixed/weld: 0 DOF]
  B --> F[Joint carries the constrained reactions]
  C --> F
  D --> F
  E --> F
```

```plot
{"title": "DOF removed per joint vs DOF it permits (spatial)", "xLabel": "DOF permitted f", "yLabel": "DOF removed = 6 - f", "xRange": [0,6], "yRange": [0,6], "grid": true, "functions": [{"expr": "6 - x", "label": "removed = 6 - f", "color": "#dc2626"}]}
```

**Next:** counting the net mobility of an assembly.
