# Solving linear systems

A linear system $A\vec{x} = \vec{b}$ asks: *what input produces this output?*
Geometrically each row is a line (or plane); the **solution is where they meet**.
Slide the right-hand side and watch the crossing point — the unique solution —
move:

```plot
{"title": "A 2×2 system = two lines; the solution is their crossing", "xLabel": "x", "yLabel": "y", "xRange": [-1, 6], "yRange": [-1, 6], "controls": [{"name": "b1", "range": [0, 8], "value": 5, "label": "row 1:  x + y = b₁"}, {"name": "b2", "range": [-4, 4], "value": 1, "label": "row 2:  x − y = b₂"}], "functions": [{"expr": "b1 - x", "label": "x + y = b₁", "color": "#2563eb"}, {"expr": "x - b2", "label": "x − y = b₂", "color": "#16a34a"}], "points": [{"xExpr": "(b1 + b2)/2", "yExpr": "(b1 - b2)/2", "label": "solution", "color": "#dc2626", "size": 7}]}
```

- **Unique solution** — lines cross at one point ($\det A \ne 0$).
- **No / infinite solutions** — lines parallel or identical ($\det A = 0$, the
  matrix is **singular**). This is *ill-conditioning's* extreme.
- **Overdetermined** (more equations than unknowns, noisy data) — no exact
  solution, so we take the **least-squares** best fit: $A^T A\,\vec{x} = A^T\vec{b}$ — the engine behind linear regression and calibration.

Under the hood, solvers use **Gaussian elimination** / **LU decomposition**, not
matrix inversion. Real uses: circuit node voltages, structural forces, chemical
balancing, GPS trilateration, and curve fitting.

**Next:** eigenvalues and the machine-learning view.
