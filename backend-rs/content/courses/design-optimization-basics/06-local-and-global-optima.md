
# Local and global optima

A point $\mathbf{x}^\*$ is a **local minimum** if no nearby feasible point has a
smaller objective; it is the **global minimum** if no feasible point anywhere is
smaller. The trouble is that most numerical methods are local: they walk downhill
and stop at the first valley they reach, which may not be the deepest.

Whether this matters depends on the landscape. A function with one bowl-shaped
valley has a single optimum, so local equals global. A **multimodal** function has
many valleys, and the starting point decides which one you land in.

```plot
{"title": "Multimodal objective: many local minima", "xLabel": "x", "yLabel": "f(x)", "xRange": [0, 10], "yRange": [-1.5, 1.5], "grid": true, "functions": [{"expr": "sin(x) + 0.2*x - 1", "label": "f(x)", "color": "#2563eb"}]}
```

Practical defenses against bad local optima: try **multiple random starts**, use
**global** (gradient-free) methods such as genetic algorithms or particle swarm,
or exploit problem structure when the function is **convex** (next lesson), where a
local optimum is guaranteed global.

```mermaid
flowchart LR
  M["Multimodal f"] --> R["Multistart local solvers"]
  M --> G["Global methods (GA, PSO)"]
  M --> C["Exploit convex structure"]
  R --> O["Best candidate optimum"]
  G --> O
  C --> O
```

**Next:** the property that makes optimization easy — convexity.
