
# Trusses: the method of joints

A **truss** is a structure of straight two-force members joined at pins. Each
member carries only **axial** force — pure tension or compression — so its line of
action lies along the member. The **method of joints** applies particle
equilibrium ($\sum F_x = 0$, $\sum F_y = 0$) at each pin, working outward from a
joint with at most two unknown members.

By convention member forces are assumed in **tension** (arrows pulling away from
the joint); a negative result means the member is actually in compression.

```mermaid
flowchart LR
  A["Find support reactions"] --> B["Pick joint with <= 2 unknowns"]
  B --> C["Sum Fx = 0, Sum Fy = 0"]
  C --> D["Solve member forces"]
  D --> E["Move to next joint"]
  E --> B
```

For a whole truss the joint equations form one large linear system $\mathbf{A}\,
\mathbf{f} = \mathbf{b}$, solved at once:

```python
import numpy as np

# Tiny 3-member truss: joints A(0,0) pin, B(4,0) roller, C(2,3).
# Members AC, BC, AB; 10 kN downward load at C.
import numpy as np
L_ac = np.hypot(2, 3); L_bc = np.hypot(2, 3)
# unit components toward C from each end
uac = np.array([2, 3]) / L_ac
ubc = np.array([-2, 3]) / L_bc
# Joint C equilibrium: F_AC*(-uac) + F_BC*(-ubc) + (0,-10000) = 0
A = np.column_stack([-uac, -ubc])
b = np.array([0.0, 10000.0])
F_ac, F_bc = np.linalg.solve(A, b)
print(f"AC = {F_ac/1e3:.2f} kN, BC = {F_bc/1e3:.2f} kN  (neg = compression)")
```

A member's required force grows as its angle to the load flattens:

```plot
{"title": "Diagonal member force vs angle (10 kN load)", "xLabel": "member angle (rad)", "yLabel": "member force (N)", "xRange": [0.2, 1.5], "yRange": [0, 30000], "grid": true, "functions": [{"expr": "10000/sin(x)", "label": "F = P/sin(theta)", "color": "#16a34a"}]}
```

**Next:** cutting through a truss with the method of sections.
