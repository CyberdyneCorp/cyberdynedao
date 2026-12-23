
# Vectors & resolving forces into components

A force in a plane is most useful when split into **rectangular components**
along the $x$ and $y$ axes. For a force of magnitude $F$ at angle $\theta$ from
the $x$-axis:

$$F_x = F\cos\theta, \qquad F_y = F\sin\theta, \qquad F = \sqrt{F_x^2 + F_y^2}.$$

The angle is recovered with $\theta = \operatorname{atan2}(F_y, F_x)$. Working in
components turns vector addition into ordinary arithmetic: add the $x$-components
and the $y$-components of every force separately, then recombine.

The horizontal component of a fixed-magnitude force falls off as the cosine of
its angle — important when deciding how much of a pull actually acts along a
member:

```plot
{"title": "Horizontal component of a 100 N force vs angle", "xLabel": "angle theta (rad)", "yLabel": "Fx (N)", "xRange": [0, 1.57], "yRange": [0, 100], "grid": true, "functions": [{"expr": "100*cos(x)", "label": "Fx = 100 cos(theta)", "color": "#2563eb"}]}
```

In Python the resultant of several forces is a single vector sum:

```python
import numpy as np

# forces given as (magnitude N, angle deg)
forces = [(100, 30), (60, 120), (80, -45)]
vecs = np.array([[F*np.cos(np.radians(a)), F*np.sin(np.radians(a))]
                 for F, a in forces])
R = vecs.sum(axis=0)
mag = np.hypot(*R)
ang = np.degrees(np.arctan2(R[1], R[0]))
print(f"Resultant: {mag:.1f} N at {ang:.1f} deg")
```

**Next:** the moment of a force — how a force tends to rotate a body.
