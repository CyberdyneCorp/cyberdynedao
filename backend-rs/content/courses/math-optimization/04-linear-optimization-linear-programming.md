# Linear optimization (Linear Programming)

A **linear program** optimises a linear objective subject to linear
inequalities:

$$\max_{\vec x}\; \vec c^{\,T}\vec x \quad \text{s.t.}\quad A\vec x \le \vec b,\;\; \vec x \ge 0.$$

The constraints carve out a **feasible region** — a convex polygon (a *polytope*
in higher dimensions). The objective's contour lines are parallel straight
lines; pushing them as far as possible in the $\vec c$ direction, the **optimum
sits at a corner (vertex)** of that region. That single fact is why the
**simplex** algorithm just walks from vertex to vertex.

Maximise $3x + 2y$ subject to $x + y \le 4$, $x + 3y \le 6$, $x,y \ge 0$. Slide
the green iso-cost line — the last vertex it touches before leaving the region is
the optimum, $(3, 1)$ with value $11$:

```plot
{"title": "LP: maximise 3x + 2y over a feasible region", "xLabel": "x", "yLabel": "y", "xRange": [0, 5], "yRange": [0, 5], "controls": [{"name": "k", "range": [0, 16], "value": 6, "label": "iso-cost level 3x+2y = k"}], "functions": [{"expr": "4 - x", "label": "x + y ≤ 4", "color": "#94a3b8"}, {"expr": "(6 - x)/3", "label": "x + 3y ≤ 6", "color": "#cbd5e1"}, {"expr": "(k - 3*x)/2", "label": "iso-cost 3x+2y = k", "color": "#16a34a"}], "series": [{"points": [[0, 0], [4, 0], [3, 1], [0, 2], [0, 0]], "label": "feasible region", "color": "#2563eb"}], "points": [{"x": 3, "y": 1, "label": "optimum (3,1), k = 11", "color": "#dc2626", "size": 8}]}
```

## Where it shows up

- **Resource allocation / production planning** — maximise profit within
  material, labour and time limits.
- **Diet & blending problems** — cheapest mix meeting nutritional bounds.
- **Logistics & transportation** — minimise shipping cost across a network.
- **Scheduling and network flow** — assign jobs, route traffic.

Every LP has a **dual** LP whose optimum equals the primal's (strong duality);
the dual variables are the *shadow prices* — how much the optimum improves per
unit of relaxed constraint.

**Next:** curved objectives — quadratic optimization.
