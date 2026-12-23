
# Multi-objective and synthesis-aware optimization

Real drug design balances **competing objectives**: potency, selectivity,
solubility, metabolic stability, toxicity and **synthesizability**. Optimizing
one alone yields useless molecules, so we treat design as **multi-objective
optimization (MOO)**.

There is rarely a single best molecule; instead a **Pareto front** of
non-dominated trade-offs. A molecule is **Pareto-optimal** if no other improves
one objective without worsening another. Methods: scalarize objectives into one
reward (weighted sum, **Chebyshev**), use **Pareto-aware** acquisition in BO
(e.g. **qEHVI**, maximizing hypervolume), or **MOO genetic algorithms** like
**NSGA-II** over generated candidates.

Crucially, a beautiful molecule no chemist can make is worthless, so
**synthesis-aware** design adds **retrosynthesis** feasibility (e.g.
**SA score**, **SCScore**, or template/transformer retrosynthesis models) as a
hard objective.

```mermaid
flowchart TB
  GEN["Generator"] --> CAND["Candidate molecules"]
  CAND --> OBJ["Score objectives: potency, ADMET, SA"]
  OBJ --> PARETO["Pareto / hypervolume selection"]
  PARETO --> RETRO["Retrosynthesis feasibility"]
  RETRO --> NEXT["Steer / propose next batch"]
  NEXT --> GEN
```

The Pareto front shows the trade-off directly: pushing potency higher forces
solubility down past a point. Designers pick operating points on this curve
rather than a single optimum.

```plot
{"title": "Potency vs solubility Pareto front", "xLabel": "potency (relative)", "yLabel": "achievable solubility", "xRange": [0, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "9/(x+1)", "label": "Pareto front", "color": "#dc2626"}]}
```

**Next:** how we benchmark and deploy these models honestly.
