
# Mobility and the Gruebler-Kutzbach criterion

How many independent motions does an assembled mechanism have? Count them with the **Gruebler-Kutzbach** mobility formula. For planar mechanisms with $n$ links (including the fixed ground), $j$ joints and $f_i$ DOF allowed by joint $i$:
$$M = 3(n-1) - \sum_{i=1}^{j}(3 - f_i).$$
For lower pairs that permit 1 DOF (pins, sliders), this reduces to the familiar $M = 3(n-1) - 2j$. The spatial version uses 6 instead of 3.

A planar **four-bar linkage** has $n=4$, $j=4$ revolute joints, giving $M = 3(3) - 2(4) = 1$ — a single input crank fully determines the motion. A slider-crank likewise gives $M=1$. $M=0$ means a structure (no motion); $M<0$ signals a statically indeterminate, over-constrained frame.

Beware **redundant constraints**: two parallel hinges on one axis count twice in the formula but remove fewer independent DOF, so the naive count can mislead — a hint of the constraint-rank issues you meet later.

```mermaid
flowchart LR
  A[Count links n incl. ground] --> B[Count joints and their DOF f_i]
  B --> C[M = 3(n-1) - sum(3 - f_i)]
  C --> D{M value}
  D -->|M=1| E[Mechanism: 1 input]
  D -->|M=0| F[Structure]
  D -->|M<0| G[Over-constrained]
```

```plot
{"title": "Planar mobility vs joint count (n=4 links, 1-DOF joints)", "xLabel": "number of joints j", "yLabel": "mobility M", "xRange": [3,6], "yRange": [-3,3], "grid": true, "functions": [{"expr": "9 - 2*x", "label": "M = 3(n-1) - 2j", "color": "#2563eb"}]}
```

**Next:** the forces and torques that drive the motion.
