
# Sketch constraints and degrees of freedom

A 2D sketch is a set of points and curves with **degrees of freedom (DOF)**.
Each point has two DOF ($x, y$), so a sketch of $N$ points starts with $2N$ DOF.
**Constraints** remove DOF until the sketch is **fully defined** (zero DOF) — it
can no longer be dragged into a different shape.

Two families of constraint:

- **Geometric** — coincident, horizontal, vertical, parallel, perpendicular,
  tangent, concentric, equal, symmetric. They relate entities to each other.
- **Dimensional** — lengths, radii, angles. They pin numeric values and become
  the *parameters* you later edit.

A sketch reaches zero DOF when constraints balance the freedoms:

$$\text{DOF} = 2 N_{\text{points}} - N_{\text{constraints}} = 0.$$

```plot
{"title": "Sketch degrees of freedom as constraints are added", "xLabel": "constraints applied", "yLabel": "remaining DOF", "xRange": [0, 8], "yRange": [0, 8], "grid": true, "functions": [{"expr": "8 - x", "label": "DOF = 2N - constraints", "color": "#2563eb"}]}
```

```mermaid
flowchart TB
  S["Sketch entities - 2N DOF"] --> GC["Geometric constraints"]
  S --> DC["Dimensional constraints"]
  GC --> FD{"DOF = 0 ?"}
  DC --> FD
  FD -->|"yes"| FULL["Fully defined - stable"]
  FD -->|"no, > 0"| UNDER["Under-defined - drags freely"]
  FD -->|"no, conflict"| OVER["Over-defined - error"]
```

An **under-defined** sketch (DOF > 0) shifts unpredictably when neighbouring
geometry changes; an **over-defined** sketch throws a conflict. Aim for exactly
zero — fully defined, no redundant constraints.

**Next:** stacking features into a history tree that remembers your intent.
