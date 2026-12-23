
# A map of optimization methods

There is no single best optimizer — the right tool depends on cost, smoothness and
dimensionality of the problem. The first big split is whether you can get
**derivatives** of the objective and constraints.

**Gradient-based** methods (steepest descent, Newton, SQP, interior-point) use
$\nabla f$ to march efficiently downhill; they are fast and scale to thousands of
variables, but need smooth functions and find only local optima. **Gradient-free**
methods (genetic algorithms, particle swarm, Nelder-Mead, simulated annealing) need
only function values, tolerate noise, discreteness and black boxes, and can escape
local optima — at the cost of many more evaluations.

```mermaid
flowchart TB
  O["Optimization methods"] --> D{"Derivatives available & cheap?"}
  D -->|"yes, smooth"| GB["Gradient-based: SQP, interior-point, Newton"]
  D -->|"no / noisy / black-box"| GF["Gradient-free: GA, PSO, Nelder-Mead, SA"]
  GB --> M{"Multiple objectives?"}
  GF --> M
  M -->|"yes"| MO["Multi-objective (Pareto, NSGA-II)"]
  M -->|"expensive sims"| SB["Surrogate-based optimization"]
```

A typical convergence history shows the objective dropping quickly then flattening
as the optimizer nears a stationary point — a useful sanity check that the run is
behaving.

```plot
{"title": "Typical convergence of an iterative optimizer", "xLabel": "iteration", "yLabel": "objective gap", "xRange": [0, 12], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "f - f* ~ exp(-0.4 k)", "color": "#2563eb"}]}
```

**Next:** check your understanding of the fundamentals.
