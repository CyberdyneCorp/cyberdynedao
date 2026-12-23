# Multi-objective optimization and the design funnel

A real candidate must be potent **and** selective **and** soluble **and**
non-toxic **and** synthesizable. These objectives conflict — pushing potency
often worsens solubility. There is no single best molecule, only a set of
**non-dominated** trade-offs: the **Pareto front**.

A molecule is **Pareto-optimal** if no other is better on every objective. A
common practical tactic is a **desirability function** $D = \left(\prod_i d_i
\right)^{1/n}$, the geometric mean of per-property desirabilities $d_i \in [0,1]$,
so any zero kills the candidate — enforcing balance, not a single inflated
metric.

```plot
{"title": "Pareto front: potency vs solubility trade-off", "xLabel": "potency (norm.)", "yLabel": "max achievable solubility", "xRange": [0, 1], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "1-x^2", "label": "Pareto front", "color": "#2563eb"}]}
```

```mermaid
flowchart LR
  Cand[Candidates] --> P[Potency model]
  Cand --> S[Solubility model]
  Cand --> T[Tox model]
  P --> D[Desirability D]
  S --> D
  T --> D
  D --> F[Pareto-optimal set]
```

**Next:** assembling everything into the modern stack.
