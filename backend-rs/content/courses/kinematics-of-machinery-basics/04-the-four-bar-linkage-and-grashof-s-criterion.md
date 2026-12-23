
# The four-bar linkage and Grashof's criterion

The four-bar is the workhorse of machine design. Whether any link can fully
**rotate** depends only on the link lengths through **Grashof's law**. Let $S$,
$L$ be the shortest and longest links and $P$, $Q$ the other two. The linkage is
**Grashof** (at least one link makes a full revolution) when

$$S + L \le P + Q$$

The position of the shortest link then sets the type:

```mermaid
flowchart LR
  G["S + L <= P + Q (Grashof)"] --> CR["Shortest is ground -> double-crank"]
  G --> CK["Shortest is a side -> crank-rocker"]
  G --> DR["Shortest is coupler -> double-rocker"]
  NG["S + L > P + Q (non-Grashof)"] --> TR["Triple-rocker (no full rotation)"]
```

A **crank-rocker** converts continuous rotation (motor crank) into oscillation
(rocker) — wipers, oil pumps, sewing machines. When $S+L = P+Q$ exactly the
linkage is at a **change point** (e.g. the parallelogram), where it can shift
between branches and may need an extra link to disambiguate.

The output rocker angle versus crank angle is nonlinear; a representative
oscillation looks like:

```plot
{"title": "Rocker output angle vs crank angle (crank-rocker)", "xLabel": "crank angle (rad)", "yLabel": "rocker angle (deg)", "xRange": [0, 6.28], "yRange": [-40, 40], "grid": true, "functions": [{"expr": "30*sin(x)", "label": "rocker oscillation", "color": "#16a34a"}]}
```

Two key performance numbers follow from geometry: the **transmission angle**
(coupler-to-rocker angle, best near 90 deg) and the **time ratio** of forward to
return stroke, which gives quick-return action.

**Next:** how the transmission angle governs force transmission.
