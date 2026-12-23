
# Multi-objective optimization and the Pareto front

Real designs juggle conflicting goals — light *and* stiff *and* cheap. With more
than one objective there is rarely a single best design; instead there is a set of
**non-dominated** designs. A design $\mathbf{a}$ **dominates** $\mathbf{b}$ if it
is at least as good on every objective and strictly better on one. The
non-dominated set is the **Pareto front**.

$$\mathbf{a} \prec \mathbf{b} \iff f_i(\mathbf{a}) \le f_i(\mathbf{b})\;\forall i
\;\;\text{and}\;\; \exists j: f_j(\mathbf{a}) < f_j(\mathbf{b}).$$

Plotting two objectives reveals the trade-off: along the front, improving one
objective necessarily worsens another.

```plot
{"title": "Pareto front: mass vs compliance", "xLabel": "mass (kg)", "yLabel": "compliance (lower = stiffer)", "xRange": [1, 6], "yRange": [0, 3], "grid": true, "functions": [{"expr": "2.4/x", "label": "Pareto front", "color": "#16a34a"}]}
```

Algorithms such as **NSGA-II** evolve a population toward the whole front in one
run. The core operation is identifying the non-dominated set:

```python
import numpy as np

def pareto_front(F):
    # Indices of non-dominated rows (minimize every column of F)
    n = len(F)
    keep = np.ones(n, dtype=bool)
    for i in range(n):
        for j in range(n):
            if i != j and np.all(F[j] <= F[i]) and np.any(F[j] < F[i]):
                keep[i] = False                  # i is dominated by j
                break
    return np.where(keep)[0]

# columns: [mass, compliance]
F = np.array([[2.0, 2.4],[3.0, 1.5],[2.5, 2.0],[4.0, 1.2],[3.5, 1.8]])
print(pareto_front(F))      # non-dominated candidate indices
```

```mermaid
flowchart LR
  POP["Population of designs"] --> EVAL["Evaluate all objectives"]
  EVAL --> RANK["Non-dominated sorting (NSGA-II)"]
  RANK --> DIV["Crowding distance - keep spread"]
  DIV --> GEN["Selection + crossover + mutation"]
  GEN -->|"next generation"| EVAL
  RANK --> FRONT["Pareto front of trade-offs"]
```

The engineer then picks a point on the front using preferences (weights, a
budget cap) — the algorithm provides options, not a verdict.

**Next:** keeping every candidate inside its constraints.
