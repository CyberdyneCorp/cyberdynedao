
# Mobility and the Gruebler-Kutzbach equation

**Mobility** $M$ is the number of independent inputs (degrees of freedom) a
mechanism needs to have a definite motion. For a **planar** mechanism the
Gruebler-Kutzbach criterion is

$$M = 3(n-1) - 2 j_1 - j_2$$

where $n$ is the number of links (including ground), $j_1$ the number of one-DOF
(lower) pairs, and $j_2$ the number of two-DOF (higher) pairs. Each free planar
body has 3 DOF; each lower pair removes 2, each higher pair removes 1.

For a four-bar: $n=4$, $j_1=4$, $j_2=0$, so $M = 3(3) - 8 = 1$. One input (turn
the crank) fully determines the motion — exactly what we want for a machine.

```plot
{"title": "Planar mobility vs number of revolute joints (n links)", "xLabel": "number of links n", "yLabel": "joints for M = 1", "xRange": [4, 12], "yRange": [4, 18], "grid": true, "functions": [{"expr": "(3*(x-1)-1)/2", "label": "j1 = (3(n-1)-1)/2", "color": "#2563eb"}]}
```

Interpreting $M$:

- $M = 1$: a constrained mechanism (one input -> definite motion).
- $M = 0$: a **structure** (no motion).
- $M < 0$: a statically indeterminate, **over-constrained** structure.
- $M \ge 2$: needs multiple inputs (e.g. a robot arm).

Beware **idle DOF** (a roller that spins freely) and special geometries
(parallelogram linkages) where Gruebler miscounts; spatial mechanisms use the
analogous formula $M = 6(n-1) - \sum (6-f_i)$.

**Next:** the four-bar linkage and Grashof's rotation criterion.
