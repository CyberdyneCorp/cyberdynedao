
# Rigid-body equilibrium in 2-D

A rigid body, unlike a particle, has size, so forces produce moments and a third
equation appears:

$$\sum F_x = 0, \qquad \sum F_y = 0, \qquad \sum M_O = 0.$$

Three equations solve for **three** unknown reactions — exactly the count for a
determinate, properly constrained planar body. Choosing the moment point $O$
wisely (at the intersection of two unknowns) eliminates them from the moment
equation, often giving one reaction directly.

For a simply supported beam of span $L$ with a point load $P$ at distance $a$
from the left pin, summing moments about each support gives the reactions

$$R_A = P\frac{L-a}{L}, \qquad R_B = P\frac{a}{L}.$$

As the load slides toward $B$, reaction $R_B$ rises linearly while $R_A$ falls:

```plot
{"title": "Support reactions vs load position (P = 1000 N, L = 4 m)", "xLabel": "load position a (m)", "yLabel": "reaction (N)", "xRange": [0, 4], "yRange": [0, 1000], "grid": true, "functions": [{"expr": "1000*(4-x)/4", "label": "R_A", "color": "#2563eb"}, {"expr": "1000*x/4", "label": "R_B", "color": "#dc2626"}]}
```

The reactions are the solution of a 3x3 linear system:

```python
import numpy as np

P, a, L = 1000.0, 1.5, 4.0   # N, m, m
# unknowns: Ax, Ay, By  (pin at A, roller at B -> vertical only)
A = np.array([[1, 0, 0],            # sum Fx
              [0, 1, 1],            # sum Fy
              [0, 0, L]])           # sum M about A
b = np.array([0.0, P, P*a])
Ax, Ay, By = np.linalg.solve(A, b)
print(f"Ax={Ax:.0f}  Ay={Ay:.0f}  By={By:.0f} N")
```

**Next:** extending equilibrium to three dimensions.
