
# Equilibrium of a particle

A **particle** is a body whose size is irrelevant, so all forces act through one
point and produce no moment. Equilibrium then requires only that the forces
balance:

$$\sum F_x = 0, \qquad \sum F_y = 0.$$

These two scalar equations solve for at most **two** unknowns. The classic case
is a weight hung from two cables: resolve each cable tension into components,
sum, and solve the resulting linear system.

For a symmetric two-cable support, each cable's tension rises sharply as the
cables flatten (small angle to the horizontal) — why a tightrope must carry huge
tension:

```plot
{"title": "Cable tension vs half-angle (1000 N load, two cables)", "xLabel": "angle from horizontal (rad)", "yLabel": "tension per cable (N)", "xRange": [0.1, 1.5], "yRange": [0, 5000], "grid": true, "functions": [{"expr": "500/sin(x)", "label": "T = W/(2 sin theta)", "color": "#dc2626"}]}
```

The same problem solved as a linear system in Python:

```python
import numpy as np

# Cables at 30 deg and 45 deg above horizontal hold a 1000 N weight.
a1, a2 = np.radians(30), np.radians(45)
A = np.array([[-np.cos(a1),  np.cos(a2)],   # sum Fx = 0
              [ np.sin(a1),  np.sin(a2)]])   # sum Fy = 0
b = np.array([0.0, 1000.0])
T1, T2 = np.linalg.solve(A, b)
print(f"T1 = {T1:.1f} N, T2 = {T2:.1f} N")
```

**Next:** test your grasp of the fundamentals.
