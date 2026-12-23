
# Equilibrium in 3-D

In space a rigid body has **six** equilibrium equations — three force and three
moment:

$$\sum F_x = \sum F_y = \sum F_z = 0, \qquad \sum M_x = \sum M_y = \sum M_z = 0.$$

Moments are now genuine vectors computed with the cross product
$\mathbf{M}_O = \mathbf{r} \times \mathbf{F}$. Forces are written as
magnitude times a **unit vector** along the line of action, $\mathbf{F} =
F\,\hat{\mathbf{u}}$, where $\hat{\mathbf{u}} = \mathbf{d}/|\mathbf{d}|$ from the
position difference $\mathbf{d}$ between the two endpoints.

```mermaid
flowchart LR
  A["Endpoints of member"] --> B["d = end - start"]
  B --> C["unit vector u = d / |d|"]
  C --> D["F vector = F * u"]
  D --> E["M = r cross F"]
```

A 3-D problem, e.g. a mast held by three guy cables, is assembled as a 6x6 (or
smaller, exploiting symmetry) linear system. NumPy handles the cross products and
the solve:

```python
import numpy as np

# Pole top at P; three cables to ground anchors A, B, C; vertical load at top.
P = np.array([0, 0, 6.0])
anchors = {"A": [4, 0, 0], "B": [-2, 3, 0], "C": [-2, -3, 0]}
dirs = {k: (np.array(a) - P) / np.linalg.norm(np.array(a) - P)
        for k, a in anchors.items()}
M = np.column_stack([dirs["A"], dirs["B"], dirs["C"]])  # 3 unknown tensions
load = np.array([0, 0, 5000.0])                          # 5 kN upward reaction needed
T = np.linalg.solve(M, load)
print("Cable tensions (N):", np.round(T, 1))
```

The tension a single inclined cable must carry to resist a fixed vertical load
blows up as it nears horizontal:

```plot
{"title": "Cable tension vs elevation angle (5 kN vertical)", "xLabel": "elevation angle (rad)", "yLabel": "tension (N)", "xRange": [0.1, 1.5], "yRange": [0, 20000], "grid": true, "functions": [{"expr": "5000/sin(x)", "label": "T = F/sin(theta)", "color": "#dc2626"}]}
```

**Next:** trusses solved by the method of joints.
