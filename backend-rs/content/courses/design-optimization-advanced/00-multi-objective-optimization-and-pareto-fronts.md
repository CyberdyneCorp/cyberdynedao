
# Multi-objective optimization and Pareto fronts

Real designs balance **competing objectives** — lighter *and* stiffer, faster *and*
cheaper. With several objectives there is rarely one best design; instead there is a
set of **non-dominated** trade-offs. Design A **dominates** B if A is at least as
good on every objective and strictly better on one. The non-dominated set is the
**Pareto front**: moving along it, you can only improve one objective by sacrificing
another.

```plot
{"title": "Pareto front: mass vs deflection trade-off", "xLabel": "mass", "yLabel": "deflection", "xRange": [1, 5], "yRange": [0, 5], "grid": true, "functions": [{"expr": "1/(x-0.8)", "label": "Pareto front (non-dominated)", "color": "#2563eb"}]}
```

Two broad strategies: **scalarization** collapses objectives into one (e.g. a
weighted sum $\sum w_k f_k$, sweeping the weights to trace the front), or
**population methods** like **NSGA-II** that evolve a whole spread of solutions in a
single run using non-dominated sorting plus a crowding-distance measure to keep the
front diverse.

```mermaid
flowchart LR
  P["Population"] --> R["Non-dominated sorting (ranks)"]
  R --> CD["Crowding distance (diversity)"]
  CD --> SEL["Select by rank then spread"]
  SEL --> GA["Crossover + mutation"]
  GA --> P2{"Converged?"}
  P2 -->|"no"| R
  P2 -->|"yes"| F["Approximate Pareto front"]
```

The decision-maker then picks a single design from the front using preferences the
optimizer was never told — keeping engineering judgement in the loop. A weighted sum
cannot reach points on a non-convex part of a front, which is why dominance-based
methods are preferred for general problems.

**Next:** optimizing when each evaluation is a costly simulation.
