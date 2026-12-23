
# Feasible region and constraints

The **feasible region** is the set of all design vectors that satisfy every
constraint and bound at once. Geometrically each inequality $g_i\le 0$ cuts the
space into an allowed half and a forbidden half; their intersection (further
sliced by equalities and bounds) is where the optimizer is permitted to roam.

A constraint is **active** at a point if it holds as an equality there ($g_i=0$) —
the design is pressed right against that limit. It is **inactive** if there is slack
($g_i<0$). Identifying which constraints will be active at the optimum is a core
engineering skill: a lightweight part is usually limited by stress *or* deflection,
rarely both at the exact same point.

```mermaid
flowchart TB
  S["Design space R^n"] --> B["Apply bounds xL <= x <= xU"]
  B --> I["Apply g(x) <= 0"]
  I --> E["Apply h(x) = 0"]
  E --> F["Feasible region (intersection)"]
  F --> A["Optimum often on active constraints"]
```

If the feasible region is **empty**, the problem is *infeasible* — the
requirements contradict each other and something must be relaxed. The plot shows a
constraint boundary $x_2 = 1 - x_1$; feasible designs sit on one side of it.

```plot
{"title": "A linear constraint boundary x1 + x2 = 1", "xLabel": "x1", "yLabel": "x2", "xRange": [0, 1.5], "yRange": [0, 1.5], "grid": true, "functions": [{"expr": "1 - x", "label": "g = 0 boundary", "color": "#dc2626"}]}
```

**Next:** what makes a point a minimum at all.
