
# Mechanism synthesis: function, path and motion

**Synthesis** is the inverse of analysis: given a desired task, find the link
geometry. Three classic problem types:

- **Function generation** — make output angle track a function of input angle,
  $\psi = f(\phi)$ (e.g. a computing linkage).
- **Path generation** — make a coupler point trace a specified curve.
- **Motion (rigid-body) generation** — guide a body through prescribed
  positions and orientations.

```mermaid
flowchart LR
  TASK["Design task"] --> TYPE{"Type?"}
  TYPE --> FUN["Function generation"]
  TYPE --> PATH["Path generation"]
  TYPE --> MOT["Motion generation (Burmester)"]
  FUN --> FREU["Freudenstein equation"]
  MOT --> BURM["Burmester curves -> link pivots"]
```

**Precision-point** synthesis matches the task exactly at a few points; error
grows between them (structural error). For function generation the
**Freudenstein equation**

$$K_1\cos\psi - K_2\cos\phi + K_3 = \cos(\phi-\psi)$$

is *linear* in the unknowns $K_1,K_2,K_3$, so three precision points give a 3x3
linear solve for the link-length ratios:

```python
import numpy as np
phi = np.radians([20, 40, 60]);  psi = np.radians([30, 55, 75])
A = np.column_stack([np.cos(psi), -np.cos(phi), np.ones(3)])
b = np.cos(phi - psi)
K1, K2, K3 = np.linalg.solve(A, b)          # Freudenstein constants -> ratios
```

For motion generation, **Burmester theory** locates the circle/center points that
guide a body through up to five finitely separated positions. Spacing precision
points by **Chebyshev** rule minimizes the worst-case structural error.

**Next:** recasting synthesis as numerical optimization.
